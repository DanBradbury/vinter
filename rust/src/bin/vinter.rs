use serde_json::{json, Value};
use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{self, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use vinter_lexer::{Diagnostic, Kind, Linter};

const USAGE: &str =
    "Usage: vinter [file.vim|directory] [--exclude=dir1,dir2] [--stdio] [--format=json]";

#[derive(Default)]
struct Options {
    target: Option<String>,
    excludes: Vec<String>,
    stdio: bool,
    json: bool,
}

impl Options {
    fn parse() -> Option<Self> {
        let mut options = Self::default();
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            let (key, value) = arg
                .split_once('=')
                .map_or((arg.as_str(), None), |(k, v)| (k, Some(v)));
            match key {
                "--format" | "--exclude" => {
                    let value = value.map(str::to_owned).or_else(|| args.next())?;
                    if key == "--format" {
                        options.json = value.eq_ignore_ascii_case("json");
                    } else {
                        options.excludes = value
                            .split(',')
                            .map(str::trim)
                            .filter(|v| !v.is_empty())
                            .map(str::to_owned)
                            .collect();
                    }
                }
                "--stdio" => options.stdio = true,
                _ if options.target.is_none() && !arg.starts_with('-') => {
                    options.target = Some(arg)
                }
                _ => {}
            }
        }
        Some(options)
    }
}

fn ignored_rules() -> Result<HashSet<String>, Box<dyn std::error::Error>> {
    let project = PathBuf::from(".vinter");
    let home = env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(|p| PathBuf::from(p).join(".vinter"));
    let Some(config) = Some(project)
        .filter(|p| p.exists())
        .or_else(|| home.filter(|p| p.exists()))
    else {
        return Ok(HashSet::new());
    };
    let config: serde_yaml_ng::Value = serde_yaml_ng::from_str(&fs::read_to_string(config)?)?;
    let Some(rules) = config.get("ignore_rules").filter(|v| !v.is_null()) else {
        return Ok(HashSet::new());
    };
    let rules = rules
        .as_sequence()
        .ok_or("ignore_rules must be a list of rule IDs")?;
    rules
        .iter()
        .map(|rule| {
            rule.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "expected a rule ID in ignore_rules".into())
        })
        .collect()
}

// Use lexical absolute paths so an exclusion also works when it does not exist.
fn absolute(path: &Path) -> io::Result<PathBuf> {
    let mut result = PathBuf::new();
    for part in env::current_dir()?.join(path).components() {
        match part {
            Component::ParentDir => {
                result.pop();
            }
            Component::CurDir => {}
            other => result.push(other.as_os_str()),
        }
    }
    Ok(result)
}

fn display(path: &Path) -> String {
    let name = path.to_string_lossy();
    if cfg!(windows) {
        name.replace('\\', "/")
    } else {
        name.into_owned()
    }
}

fn is_vim_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        if cfg!(windows) {
            ext.eq_ignore_ascii_case("vim")
        } else {
            ext == "vim"
        }
    }) && path.is_file()
}

fn vim_files(target: &Path, excludes: &[String]) -> io::Result<Vec<String>> {
    let directory = target.is_dir();
    let base = if directory {
        target
    } else {
        target.parent().unwrap_or(Path::new("."))
    };
    let skips: Vec<_> = excludes
        .iter()
        .map(|s| absolute(&base.join(s)))
        .collect::<io::Result<_>>()?;
    let excluded = |path: &Path| -> io::Result<bool> {
        if skips.is_empty() {
            return Ok(false);
        }
        let path = absolute(path)?;
        Ok(skips
            .iter()
            .any(|dir| path != *dir && path.starts_with(dir)))
    };
    if !directory {
        return Ok(if excluded(target)? {
            Vec::new()
        } else {
            vec![target.to_string_lossy().into_owned()]
        });
    }
    let mut dirs = vec![target.to_path_buf()];
    let mut paths = Vec::new();
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            if excluded(&path)? {
                continue;
            }
            if entry.file_type()?.is_dir() {
                if !skips.is_empty() && skips.contains(&absolute(&path)?) {
                    continue;
                }
                dirs.push(path);
            } else if is_vim_file(&path) {
                paths.push(display(&path));
            }
        }
    }
    paths.sort();
    Ok(paths)
}

fn offense(issue: &Diagnostic) -> Value {
    let (severity, rule) = match &issue.kind {
        Kind::Error => ("fatal", None),
        Kind::Warning => ("warning", None),
        Kind::Rule(id) => ("convention", Some(id)),
    };
    json!({
        "severity": severity,
        "message": issue.message,
        "cop_name": rule,
        "corrected": false,
        "correctable": false,
        "location": {
            "start_line": issue.line, "start_column": issue.column,
            "last_line": issue.line, "last_column": issue.column,
            "length": 0, "line": issue.line, "column": issue.column,
        }
    })
}

fn print_issues(
    out: &mut impl Write,
    path: &str,
    issues: &[Diagnostic],
    count: usize,
) -> io::Result<()> {
    if issues.is_empty() {
        if count == 1 {
            writeln!(out, "No issues found in {path}")?;
        }
        return Ok(());
    }
    if count > 1 {
        writeln!(out, "Found {} issues in {path}:", issues.len())?;
    }
    for issue in issues {
        let label = match &issue.kind {
            Kind::Error => "ERROR".into(),
            Kind::Warning => "WARNING".into(),
            Kind::Rule(id) => format!("RULE({id})"),
        };
        writeln!(
            out,
            "{path}:{}:{}: {label}: {}",
            issue.line, issue.column, issue.message
        )?;
    }
    Ok(())
}

fn run(out: &mut impl Write) -> Result<u8, Box<dyn std::error::Error>> {
    let Some(opts) = Options::parse() else {
        writeln!(out, "{USAGE}")?;
        return Ok(1);
    };
    let mut linter = Linter::default();
    linter.ignored_rules = ignored_rules()?;
    let mut input = String::new();
    let paths = if opts.stdio {
        io::stdin().read_to_string(&mut input)?;
        if input.is_empty() {
            writeln!(out, "No input received on stdin")?;
            return Ok(0);
        }
        vec!["stdin".into()]
    } else {
        let Some(target) = opts.target else {
            writeln!(out, "{USAGE}")?;
            return Ok(1);
        };
        if !Path::new(&target).exists() {
            writeln!(out, "Error: File or directory not found: {target}")?;
            return Ok(1);
        }
        let paths = vim_files(Path::new(&target), &opts.excludes)?;
        if paths.is_empty() {
            writeln!(out, "No .vim files found in {target}")?;
            return Ok(0);
        }
        paths
    };
    let mut total = 0;
    let mut files = Vec::new();
    for path in &paths {
        if !opts.stdio {
            input = fs::read_to_string(path)?;
        }
        if cfg!(windows) && input.contains("\r\n") {
            input = input.replace("\r\n", "\n");
        }
        let issues = linter.lint(&input);
        total += issues.len();
        if opts.json {
            files.push(
                json!({"path":path,"offenses":issues.iter().map(offense).collect::<Vec<_>>()}),
            );
        } else {
            print_issues(out, path, &issues, paths.len())?;
        }
    }
    if opts.json {
        let report = json!({
            "metadata":{"rubocop_version":env!("CARGO_PKG_VERSION"),"vinter_version":env!("CARGO_PKG_VERSION"),"engine":"rust"},
            "files":files,"summary":{"offense_count":total,"target_file_count":paths.len(),"inspected_file_count":paths.len()}
        });
        serde_json::to_writer(&mut *out, &report)?;
        writeln!(out)?;
    }
    Ok(u8::from(total != 0))
}

// Ruby's text-mode stdout emits CRLF on Windows, including inside diagnostics.
#[cfg(windows)]
struct TextOutput<W>(W);

#[cfg(windows)]
impl<W: Write> Write for TextOutput<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for segment in bytes.split_inclusive(|byte| *byte == b'\n') {
            if let Some(line) = segment.strip_suffix(b"\n") {
                self.0.write_all(line)?;
                self.0.write_all(b"\r\n")?;
            } else {
                self.0.write_all(segment)?;
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

fn main() -> ExitCode {
    let stdout = BufWriter::new(io::stdout().lock());
    #[cfg(windows)]
    let mut out = TextOutput(stdout);
    #[cfg(not(windows))]
    let mut out = stdout;
    match run(&mut out).and_then(|code| {
        out.flush()?;
        Ok(code)
    }) {
        Ok(code) => ExitCode::from(code),
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("vinter: {e}");
            ExitCode::FAILURE
        }
    }
}
