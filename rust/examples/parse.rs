//! Developer tool for comparing parse trees against Vinter's Ruby reference.
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs, io};
use vinter_lexer::{parse, parse_initializer};

fn run() -> io::Result<()> {
    let mut initializer = false;
    let mut path: Option<PathBuf> = None;
    for arg in env::args_os().skip(1) {
        if arg == "--initializer" {
            initializer = true;
        } else if path.is_none() {
            path = Some(PathBuf::from(arg));
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: parse [--initializer] [file]",
            ));
        }
    }
    let source = match path {
        Some(file) => fs::read_to_string(file)?,
        None => {
            let mut s = String::new();
            io::stdin().read_to_string(&mut s)?;
            s
        }
    };
    let result = if initializer {
        parse_initializer(&source)
    } else {
        parse(&source)
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    serde_json::to_writer(&mut out, &result)?;
    out.write_all(b"\n")?;
    out.flush()
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("parse: {err}");
            ExitCode::FAILURE
        }
    }
}
