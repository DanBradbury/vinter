//! Tokenization of Vim9 and legacy Vimscript for Vinter.
mod lexer;
mod patterns;

pub use lexer::tokenize;

/// A Vimscript token. Lines and character columns are one-based.
/// Terminal mapping tokens store their right-hand side in `arguments`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token<'a> {
    pub kind: &'static str,
    pub value: &'a str,
    pub line: usize,
    pub column: usize,
    pub arguments: Option<&'a str>,
}
