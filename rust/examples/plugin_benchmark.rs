use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use vinter_lexer::{Kind, Linter};

fn discover(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            discover(&path, files)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "vim") {
            files.push(path);
        }
    }
    Ok(())
}

#[derive(Default)]
struct Counts {
    files: usize,
    lines: usize,
    elapsed: Duration,
    errors: usize,
    warnings: usize,
    findings: usize,
}

impl Counts {
    fn print(&self, name: &str, revision: &str) {
        let seconds = self.elapsed.as_secs_f64();
        let rate = if self.lines == 0 {
            0.0
        } else {
            self.lines as f64 / seconds
        };
        println!(
            "| {name} | {revision} | {} | {} | {seconds:.4} | {rate:.0} | {} | {} | {} |",
            self.files, self.lines, self.errors, self.warnings, self.findings
        );
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let roots: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    if roots.is_empty() {
        return Err("expected one or more plugin checkout directories".into());
    }
    println!(
        "# Vinter plugin benchmark\n\nVinter {} · Rust · {}-{}\n",
        env!("CARGO_PKG_VERSION"),
        env::consts::ARCH,
        env::consts::OS
    );
    println!("| Checkout | Revision | Files | LOC | Seconds | LOC/s | Errors | Warnings | All findings |");
    println!("|---|---|---:|---:|---:|---:|---:|---:|---:|");
    let mut total = Counts::default();
    for root in roots {
        let revision = Command::new("git")
            .current_dir(&root)
            .args(["rev-parse", "HEAD"])
            .output()?;
        if !revision.status.success() {
            return Err(format!("missing Git revision for {}", root.display()).into());
        }
        let mut files = Vec::new();
        discover(&root, &mut files)?;
        files.sort();
        let mut counts = Counts::default();
        let mut scripts = Vec::new();
        for path in files {
            let bytes = fs::read(&path)?;
            let first = bytes
                .split(|&byte| byte == b'\n')
                .next()
                .unwrap_or_default();
            let first = first.strip_prefix(b"\xef\xbb\xbf").unwrap_or(first);
            let start = first
                .iter()
                .position(|b| !matches!(b, b' ' | b'\t'))
                .unwrap_or(first.len());
            if first[start..]
                .strip_prefix(b"vim9script")
                .is_some_and(|rest| rest.is_empty() || rest[0].is_ascii_whitespace())
            {
                counts.lines += bytes.split_inclusive(|&byte| byte == b'\n').count();
                scripts.push(path);
            }
        }
        counts.files = scripts.len();
        let linter = Linter::default();
        let start = Instant::now();
        for path in scripts {
            let source = fs::read_to_string(path)?;
            for issue in linter.lint(&source.replace("\r\n", "\n")) {
                counts.findings += 1;
                match issue.kind {
                    Kind::Error => counts.errors += 1,
                    Kind::Warning => counts.warnings += 1,
                    Kind::Rule(_) => {}
                }
            }
        }
        counts.elapsed = start.elapsed();
        counts.print(
            &root
                .canonicalize()?
                .file_name()
                .unwrap_or(root.as_os_str())
                .to_string_lossy(),
            std::str::from_utf8(&revision.stdout)?.trim(),
        );
        total.files += counts.files;
        total.lines += counts.lines;
        total.elapsed += counts.elapsed;
        total.errors += counts.errors;
        total.warnings += counts.warnings;
        total.findings += counts.findings;
    }
    total.print("Total", "");
    Ok(())
}
