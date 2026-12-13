use std::env;
use std::fs;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;
use vinter_lexer::{tokenize, Token};

fn json_string(out: &mut impl Write, value: &str) -> io::Result<()> {
    out.write_all(b"\"")?;
    let mut start = 0;
    for (i, &byte) in value.as_bytes().iter().enumerate() {
        if byte < 0x20 || matches!(byte, b'"' | b'\\') {
            out.write_all(&value.as_bytes()[start..i])?;
            match byte {
                b'"' => out.write_all(br#"\""#)?,
                b'\\' => out.write_all(br"\\")?,
                b'\n' => out.write_all(br"\n")?,
                b'\r' => out.write_all(br"\r")?,
                b'\t' => out.write_all(br"\t")?,
                _ => write!(out, "\\u{:04x}", byte)?,
            }
            start = i + 1;
        }
    }
    out.write_all(&value.as_bytes()[start..])?;
    out.write_all(b"\"")
}

fn write_tokens(out: &mut impl Write, tokens: &[Token<'_>]) -> io::Result<()> {
    out.write_all(b"[")?;
    for (index, token) in tokens.iter().enumerate() {
        if index > 0 {
            out.write_all(b",")?;
        }
        out.write_all(br#"{"type":"#)?;
        json_string(out, token.kind)?;
        out.write_all(br#","value":"#)?;
        json_string(out, token.value)?;
        write!(out, ",\"line\":{},\"column\":{}", token.line, token.column)?;
        if let Some(arguments) = token.arguments {
            out.write_all(br#","arguments":"#)?;
            json_string(out, arguments)?;
        }
        out.write_all(b"}")?;
    }
    out.write_all(b"]\n")?;
    out.flush()
}

fn run() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let path = args.next();
    if args.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected at most one input file",
        ));
    }
    let source = match path {
        Some(path) => fs::read_to_string(path)?,
        None => {
            let mut text = String::new();
            io::stdin().read_to_string(&mut text)?;
            text
        }
    };
    write_tokens(&mut BufWriter::new(io::stdout().lock()), &tokenize(&source))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vinter-lex: {error}");
            ExitCode::FAILURE
        }
    }
}
