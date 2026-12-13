//! Ordered fallback rules for tokens without context-sensitive Vim syntax.

const BUILTINS: &[&str] = include!("builtins.rs");
const WORD_BOUNDARIES: &[u32] = include!("word_boundaries.rs");

/// Ruby's UTF-8 word boundary includes combining marks and connector punctuation.
pub(crate) fn word_character(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    WORD_BOUNDARIES.partition_point(|boundary| *boundary <= c as u32) % 2 == 1
}

fn word_starts_at(input: &str, position: usize) -> bool {
    input[position..].chars().next().is_some_and(word_character)
}

fn ascii_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn take_while(bytes: &[u8], start: usize, accept: impl Fn(u8) -> bool) -> usize {
    start
        + bytes[start..]
            .iter()
            .take_while(|&&byte| accept(byte))
            .count()
}

fn keyword(name: &str) -> bool {
    matches!(
        name,
        "if" | "else"
            | "elseif"
            | "endif"
            | "while"
            | "endwhile"
            | "for"
            | "endfor"
            | "def"
            | "enddef"
            | "function"
            | "endfunction"
            | "endfunc"
            | "return"
            | "const"
            | "var"
            | "final"
            | "import"
            | "export"
            | "class"
            | "extends"
            | "static"
            | "enum"
            | "vim9script"
            | "scriptencoding"
            | "abort"
            | "autocmd"
            | "echom"
            | "echoerr"
            | "echohl"
            | "echomsg"
            | "let"
            | "unlet"
            | "continue"
            | "break"
            | "try"
            | "catch"
            | "finally"
            | "endtry"
            | "throw"
            | "runtime"
            | "silent"
            | "delete"
            | "command"
            | "call"
            | "set"
            | "setlocal"
            | "syntax"
            | "sleep"
            | "source"
            | "nnoremap"
            | "nmap"
            | "inoremap"
            | "imap"
            | "vnoremap"
            | "vmap"
            | "xnoremap"
            | "xmap"
            | "cnoremap"
            | "cmap"
            | "noremap"
    )
}

fn encoding(name: &str) -> bool {
    matches!(
        name,
        "latin1"
            | "iso"
            | "koi8"
            | "macroman"
            | "cp437"
            | "cp737"
            | "cp775"
            | "cp850"
            | "cp852"
            | "cp855"
            | "cp857"
            | "cp860"
            | "cp861"
            | "cp862"
            | "cp863"
            | "cp865"
            | "cp866"
            | "cp869"
            | "cp874"
            | "cp1250"
            | "cp1251"
            | "cp1253"
            | "cp1254"
            | "cp1255"
            | "cp1256"
            | "cp1257"
            | "cp1258"
            | "cp932"
            | "euc-jp"
            | "sjis"
            | "cp949"
            | "euc-kr"
            | "cp936"
            | "euc-cn"
            | "cp950"
            | "big5"
            | "euc-tw"
            | "utf-8"
            | "ucs-2"
            | "ucs-21e"
            | "utf-16"
            | "utf-16le"
            | "ucs-4"
            | "ucs-4le"
            | "ansi"
            | "japan"
            | "korea"
            | "prc"
            | "chinese"
            | "taiwan"
            | "utf8"
            | "unicode"
            | "ucs2be"
            | "ucs-2be"
            | "ucs-4be"
            | "utf-32"
            | "utf-32le"
    )
}

fn word_token(input: &str, after_echohl: bool) -> (&'static str, usize) {
    let bytes = input.as_bytes();
    let end = take_while(bytes, 1, ascii_word);
    let name = &input[..end];
    let next = bytes.get(end);
    if !word_starts_at(input, end) {
        if keyword(name) {
            return ("keyword", end);
        }
        if encoding(name) {
            return ("encodings", end);
        }
        if matches!(name, "euc" | "utf" | "ucs") && next == Some(&b'-') {
            let full = take_while(bytes, end + 1, ascii_word);
            if encoding(&input[..full]) && !word_starts_at(input, full) {
                return ("encodings", full);
            }
        }
        if matches!(name, "number" | "list" | "dict" | "void" | "string") {
            return ("type", end);
        }
        if matches!(name, "execute" | "exec" | "exe") && !matches!(next, Some(b':' | b'(' | b'.')) {
            return ("exec_command", input.find('\n').unwrap_or(input.len()));
        }
    }
    if !after_echohl && matches!(name, "normal" | "norm") {
        return ("mode_command", input.find('\n').unwrap_or(input.len()));
    }
    // The Ruby builtin token includes the opening paren and requires a word
    // boundary after it, so len(x) matches while len([]) does not.
    if next == Some(&b'(')
        && word_starts_at(input, end + 1)
        && BUILTINS.binary_search(&name).is_ok()
    {
        return ("builtin_funcs", end + 1);
    }
    let identifier_end = take_while(bytes, end, |byte| ascii_word(byte) || byte == b'#');
    ("identifier", identifier_end)
}

fn number_length(input: &str) -> Option<usize> {
    let bytes = input.as_bytes();
    if bytes[0] == b'0' && bytes.len() > 2 {
        let accept: Option<fn(u8) -> bool> = match bytes[1] {
            b'x' | b'X' => Some(|byte| byte.is_ascii_hexdigit()),
            b'o' | b'O' => Some(|byte| matches!(byte, b'0'..=b'7')),
            b'b' | b'B' => Some(|byte| matches!(byte, b'0' | b'1')),
            _ => None,
        };
        if let Some(accept) = accept {
            let end = take_while(bytes, 2, accept);
            if end > 2 && !word_starts_at(input, end) {
                return Some(end);
            }
        }
    }

    let integer = take_while(bytes, 0, |byte| byte.is_ascii_digit());
    let mut end = integer;
    if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
        end = take_while(bytes, end + 1, |byte| byte.is_ascii_digit());
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let mut start = end + 1;
        if matches!(bytes.get(start), Some(b'+' | b'-')) {
            start += 1;
        }
        if bytes.get(start).is_some_and(u8::is_ascii_digit) {
            end = take_while(bytes, start, |byte| byte.is_ascii_digit());
        }
    }
    if matches!(bytes.get(end), Some(b's' | b'm' | b'h')) {
        end += 1;
    }
    if !word_starts_at(input, end) {
        return Some(end);
    }
    // A failed fractional literal may still have an integer boundary before its dot.
    (bytes.get(integer) == Some(&b'.')).then_some(integer)
}

/// Number matching has already failed. Every remaining decimal suffix sees
/// the same invalid boundary. Only a final zero may start a radix literal.
pub(crate) fn unmatched_digit_run(input: &str) -> usize {
    let bytes = input.as_bytes();
    let end = take_while(bytes, 0, |byte| byte.is_ascii_digit());
    debug_assert!(end > 0);
    if end > 1
        && bytes[end - 1] == b'0'
        && matches!(
            bytes.get(end),
            Some(b'x' | b'X' | b'o' | b'O' | b'b' | b'B')
        )
    {
        end - 1
    } else {
        end
    }
}

/// Return the Ruby token type and the number of source bytes consumed.
pub(crate) fn match_token(input: &str, after_echohl: bool) -> Option<(&'static str, usize)> {
    let bytes = input.as_bytes();
    let kind = match *bytes.first()? {
        b'a'..=b'z' | b'A'..=b'Z' | b'_' => return Some(word_token(input, after_echohl)),
        b'0'..=b'9' => return number_length(input).map(|len| ("number", len)),
        b'$' if bytes
            .get(1)
            .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_') =>
        {
            return Some(("environment_variable", take_while(bytes, 2, ascii_word)));
        }
        b'#' => return Some(("comment", input.find('\n').unwrap_or(input.len()))),
        b'=' if input.starts_with("=<<") => return Some(("heredoc", 3)),
        b'+' | b'-' | b'*' | b'/' | b'=' | b'%' | b'<' | b'>' | b'!' | b'&' | b'|' | b'.' => {
            "operator"
        }
        b'{' => "brace_open",
        b'}' => "brace_close",
        b'(' => "paren_open",
        b')' => "paren_close",
        b'[' => "bracket_open",
        b']' => "bracket_close",
        b':' => "colon",
        b';' => "semicolon",
        b',' => "comma",
        b'\\' => "backslash",
        b'?' => "question_mark",
        _ => return None,
    };
    Some((kind, 1))
}

#[cfg(test)]
mod tests {
    use super::{match_token, word_character};

    #[test]
    fn a_long_malformed_number_keeps_each_unknown_digit_and_its_location() {
        let source = format!("{}bad", "7".repeat(100_000));
        let tokens = crate::tokenize(&source);
        assert_eq!(tokens.len(), 100_001);
        for (index, token) in tokens[..100_000].iter().enumerate() {
            assert_eq!(
                (token.kind, token.value, token.line, token.column),
                ("unknown", "7", 1, index + 1)
            );
        }
        assert_eq!(
            (
                tokens[100_000].kind,
                tokens[100_000].value,
                tokens[100_000].column
            ),
            ("identifier", "bad", 100_001)
        );
    }

    #[test]
    fn a_valid_radix_literal_can_follow_rejected_decimal_digits() {
        for tail in ["0XFe", "0o37", "0B110"] {
            let source = format!("120{tail}");
            let tokens = crate::tokenize(&source);
            let values: Vec<_> = tokens
                .iter()
                .map(|token| (token.kind, token.value))
                .collect();
            assert_eq!(
                values,
                [
                    ("unknown", "1"),
                    ("unknown", "2"),
                    ("unknown", "0"),
                    ("number", tail)
                ]
            );
        }
    }

    #[test]
    fn names_follow_rubys_word_boundaries_and_priority() {
        let cases = [
            ("if#one", "keyword", "if"),
            ("if\u{301}", "identifier", "if"),
            ("if\u{2014}", "keyword", "if"),
            ("echo#one", "identifier", "echo#one"),
            ("len(\u{732b})", "builtin_funcs", "len("),
            ("len([])", "identifier", "len"),
            ("execute(x)", "builtin_funcs", "execute("),
            ("execute:y", "identifier", "execute"),
            ("exec foo\r\nnext", "exec_command", "exec foo\r"),
            ("ucs-21e#x", "encodings", "ucs-21e"),
            ("ucs-21e2", "identifier", "ucs"),
            ("Normal", "identifier", "Normal"),
            ("normal!foo", "mode_command", "normal!foo"),
        ];
        for (source, kind, value) in cases {
            assert_eq!(
                match_token(source, false),
                Some((kind, value.len())),
                "{source:?}"
            );
        }
        assert_eq!(match_token("normal! x", true), Some(("identifier", 6)));
    }

    #[test]
    fn malformed_numbers_only_fall_back_at_a_valid_boundary() {
        for (source, end) in [
            ("0xffa,", Some(5)),
            ("0XFG", None),
            ("0b012", None),
            ("0o67", Some(4)),
            ("1e-43h", Some(6)),
            ("1.2e+", Some(1)),
            ("2.3hfoo", Some(1)),
            ("2e-3hfoo", None),
            ("3\u{203F}", None),
        ] {
            assert_eq!(
                match_token(source, false),
                end.map(|length| ("number", length)),
                "{source:?}"
            );
        }
    }

    #[test]
    fn unicode_word_boundaries_match_ruby_for_marks_numbers_and_connectors() {
        for word in [
            'A', '_', '\u{301}', '\u{203F}', '\u{b2}', '\u{24b6}', '\u{4e2d}',
        ] {
            assert!(word_character(word));
        }
        for nonword in ['@', '\u{200d}', '\u{2014}', '\u{1f642}'] {
            assert!(!word_character(nonword));
        }
    }
}
