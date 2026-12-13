use std::env;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;
use vinter_lexer::tokenize;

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
    let pass = || {
        inputs
            .iter()
            .map(|s| black_box(tokenize(s)).len())
            .sum::<usize>()
    };
    let count = pass();
    let mut times = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        assert_eq!(pass(), count);
        times.push(start.elapsed());
    }
    times.sort();
    let seconds = times[2].as_secs_f64();

    println!(
        "{} files, {count} tokens. Median lex time: {:.2} ms",
        paths.len(),
        seconds * 1000.0
    );
}
