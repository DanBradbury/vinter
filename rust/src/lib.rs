//! Vim9 and legacy Vimscript tokenization, parsing, and linting.
mod lexer;
mod linter;
mod parser;
mod patterns;

pub use lexer::tokenize;
pub use linter::{Diagnostic, Finding, Kind, Linter, Rule};
pub use parser::{parse, parse_initializer};

/// A Vimscript token. Lines and character columns are one-based.
/// Terminal mapping tokens store their right-hand side in `arguments`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Token<'a> {
    pub kind: &'static str,
    pub value: &'a str,
    pub line: usize,
    pub column: usize,
    pub arguments: Option<&'a str>,
}
