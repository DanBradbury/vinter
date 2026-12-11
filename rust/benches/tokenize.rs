use std::env;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use vinter_lexer::tokenize;

// Both runtimes preload the same files, warm up once, and time five complete
// passes. Process startup, file I/O and token serialization are excluded.
const RUBY_BENCH: &str = r#"
require 'vinter/lexer'
inputs = ARGV.map { |path| File.binread(path).force_encoding(Encoding::UTF_8) }
lex = -> { inputs.sum { |input| Vinter::Lexer.new(input).tokenize.length } }
count = lex.call
seconds = Array.new(5) do
  start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  raise 'unstable token count' unless lex.call == count
  Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
end
puts count, seconds.sort[2]
"#;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut paths: Vec<PathBuf> = env::args_os()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .map(PathBuf::from)
        .collect();
    if paths.is_empty() {
        paths = fs::read_dir(root.join("samples"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "vim"))
            .collect();
        paths.sort();
    }
    let inputs: Vec<String> = paths
        .iter()
        .map(|p| fs::read_to_string(p).unwrap())
        .collect();
    let rust_pass = || {
        inputs
            .iter()
            .map(|s| black_box(tokenize(s)).len())
            .sum::<usize>()
    };
    let count = rust_pass();
    let mut times = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        assert_eq!(rust_pass(), count);
        times.push(start.elapsed());
    }
    times.sort();
    let rust_seconds = times[2].as_secs_f64();

    let ruby = Command::new("ruby")
        .arg("-I")
        .arg(root.join("lib"))
        .args(["-e", RUBY_BENCH, "--"])
        .args(&paths)
        .output()
        .expect("Ruby on PATH");
    assert!(
        ruby.status.success(),
        "{}",
        String::from_utf8_lossy(&ruby.stderr)
    );
    let output = String::from_utf8(ruby.stdout).unwrap();
    let mut lines = output.lines();
    assert_eq!(lines.next().unwrap().parse::<usize>().unwrap(), count);
    let ruby_seconds: f64 = lines.next().unwrap().parse().unwrap();
    println!(
        "{} files, {count} tokens. Median lex time: Ruby {:.2} ms, Rust {:.2} ms ({:.1}x).",
        paths.len(),
        ruby_seconds * 1000.0,
        rust_seconds * 1000.0,
        ruby_seconds / rust_seconds
    );
}
