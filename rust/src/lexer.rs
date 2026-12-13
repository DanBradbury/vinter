use crate::{patterns, Token};
use std::collections::HashSet;

/// Tokenize one UTF-8 buffer. Columns count Unicode characters, starting at one.
pub fn tokenize(source: &str) -> Vec<Token<'_>> {
    let mut scanner = Scanner {
        source,
        offset: 0,
        line: 1,
        column: 1,
        vim9: false,
        variables: HashSet::new(),
        tokens: Vec::new(),
    };
    while scanner.offset < source.len() {
        scanner.next();
    }
    scanner.tokens
}

struct Scanner<'a> {
    source: &'a str,
    offset: usize,
    line: usize,
    column: usize,
    vim9: bool,
    variables: HashSet<&'a str>,
    tokens: Vec<Token<'a>>,
}

impl<'a> Scanner<'a> {
    fn rest(&self) -> &'a str {
        &self.source[self.offset..]
    }

    fn push(&mut self, kind: &'static str, value: &'a str, column: usize) {
        self.tokens.push(Token {
            kind,
            value,
            line: self.line,
            column,
            arguments: None,
        });
    }

    fn emit(&mut self, kind: &'static str, length: usize) {
        let value = &self.rest()[..length];
        self.push(kind, value, self.column);
        self.column += value.chars().count();
        self.offset += length;
    }

    fn trailing_comment(&self) -> bool {
        let Some(prev) = self.tokens.last() else {
            return false;
        };
        if prev.line != self.line || !self.source[..self.offset].ends_with([' ', '\t']) {
            return false;
        }
        if prev.kind == "keyword"
            && matches!(
                prev.value,
                "else" | "endif" | "endfor" | "endwhile" | "endfunction"
            )
        {
            return true;
        }
        if !matches!(
            prev.kind,
            "number"
                | "string"
                | "identifier"
                | "type"
                | "paren_close"
                | "bracket_close"
                | "brace_close"
                | "option_variable"
                | "global_variable"
                | "local_variable"
                | "arg_variable"
        ) {
            return false;
        }
        self.tokens
            .iter()
            .rev()
            .take_while(|t| t.line == self.line)
            .last()
            .is_some_and(|t| {
                matches!(
                    t.value,
                    "let" | "const" | "set" | "setlocal" | "for" | "if" | "elseif" | "while"
                )
            })
    }

    fn regex_context(&self) -> bool {
        self.tokens.iter().rev().take(3).any(|t| {
            (t.line == self.line
                && matches!(t.value, "syntax" | "syn")
                && matches!(t.kind, "identifier" | "keyword"))
                || (t.kind == "identifier" && matches!(t.value, "region" | "keyword"))
                || (t.kind == "operator"
                    && matches!(t.value, "=~" | "!~" | "=~#" | "!~#" | "=~?" | "!~?"))
        })
    }

    fn next(&mut self) {
        let rest = self.rest();
        let first = rest.as_bytes()[0];
        if space(first) {
            let length = rest.bytes().take_while(|b| space(*b)).count();
            let whitespace = &rest[..length];
            if let Some((_, indent)) = whitespace.rsplit_once('\n') {
                self.line += whitespace.bytes().filter(|b| *b == b'\n').count();
                self.column = 1 + indent.len();
            } else {
                self.column += length
            }
            self.offset += length;
            return;
        }
        let preceding = self.source[..self.offset].trim_end_matches([' ', '\t']);
        let line_start = preceding.is_empty() || preceding.ends_with('\n');
        let command_start = line_start || self.tokens.last().is_some_and(|t| t.value == "|");
        if first == b'"' && !self.vim9 && (line_start || self.trailing_comment()) {
            self.emit("comment", rest.find('\n').unwrap_or(rest.len()));
            return;
        }
        if first == b's' && command_start && self.syntax_command() {
            return;
        }
        if first == b':' && line_start && ex_command(rest) {
            self.emit("ex_command_line", command_tail(rest, false));
            return;
        }
        if first == b't' && command_start && self.terminal_mapping() {
            return;
        }
        let interpolated = rest.starts_with("$'") || rest.starts_with("$\"");
        if matches!(first, b'\'' | b'"') || interpolated {
            let end = quoted_end(rest, interpolated);
            let newlines = rest[..end].bytes().filter(|&b| b == b'\n').count();
            self.emit(
                if interpolated {
                    "interpolated_string"
                } else {
                    "string"
                },
                end,
            );
            // Ruby counts the full token width even when the string spans lines.
            self.line += newlines;
            return;
        }
        if let Some((kind, length)) = self.special_token(rest) {
            if kind == "compound_operator" {
                if let Some(last) = self.tokens.last_mut() {
                    if last.kind == "keyword" && self.variables.contains(last.value) {
                        last.kind = "identifier";
                    }
                }
            }
            self.emit(kind, length);
            return;
        }
        let after_echohl = self
            .tokens
            .last()
            .is_some_and(|t| t.value == "echohl" && t.line == self.line);
        if let Some((mut kind, length)) = patterns::match_token(rest, after_echohl) {
            let value = &rest[..length];
            if matches!(kind, "identifier" | "keyword" | "type")
                && self
                    .tokens
                    .last()
                    .is_some_and(|t| t.kind == "keyword" && declaration(t.value))
            {
                self.variables.insert(value);
                kind = "identifier";
            }
            if line_start && kind == "keyword" && value == "vim9script" {
                self.vim9 = true
            }
            self.emit(kind, length);
        } else if first.is_ascii_digit() {
            for _ in 0..patterns::unmatched_digit_run(rest) {
                self.emit("unknown", 1);
            }
        } else {
            self.emit("unknown", rest.chars().next().unwrap().len_utf8());
        }
    }

    fn special_token(&self, rest: &str) -> Option<(&'static str, usize)> {
        let b = rest.as_bytes();
        if b[0] == b'<' {
            if let Some(s) = prefix(rest, &["<q-args>", "<f-args>", "<args>", "<q-mods>"]) {
                return Some(("command_arg_placeholder", s.len()));
            }
            if prefix(rest, &["<CR>", "<Esc>", "<Tab>", "<Space>", "<C-"]).is_some() {
                if let Some(end) = rest.find('>') {
                    return Some(("special_key", end + 1));
                }
            }
        }
        if rest.starts_with("silent!") {
            return Some(("silent_bang", 7));
        }
        if let Some(token) = scoped_variable(rest) {
            return Some(token);
        }
        if matches!(b[0], b'g' | b'b' | b'w' | b't')
            && b.get(1) == Some(&b':')
            && !self
                .tokens
                .last()
                .is_some_and(|t| t.line == self.line && declaration(t.value))
        {
            return Some(("namespace_prefix", 2));
        }
        if let Some(s) = prefix(rest, &["+=", "-=", "*=", "/=", "..=", ".="]) {
            return Some(("compound_operator", s.len()));
        }
        if rest.starts_with("...") {
            return Some(("ellipsis", 3));
        }
        if let Some(s) = multi_operator(rest) {
            return Some(("operator", s.len()));
        }
        if b[0] == b'/' && self.regex_context() {
            if let Some(end) = delimited_end(rest, false) {
                return Some(("regex", end));
            }
        }
        if b[0] == b'#'
            && b.get(1..7)
                .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
        {
            return Some(("hex_color", 7));
        }
        if b[0] == b'@'
            && b.get(1)
                .is_some_and(|b| b.is_ascii_alphanumeric() || b"\":.%#=*+~_/-".contains(b))
        {
            return Some(("register_access", 2));
        }
        None
    }

    fn terminal_mapping(&mut self) -> bool {
        let rest = self.rest();
        let Some(cmd) = prefix(rest, &["tnoremap", "tmap"]) else {
            return false;
        };
        let tail = &rest[cmd.len()..];
        if !(tail.starts_with([' ', '\t', '\n'])
            || tail.starts_with("\r\n")
            || tail.is_empty()
            || tail == "\r")
        {
            return false;
        }
        let end = cmd.len() + command_tail(tail, true);
        self.tokens.push(Token {
            kind: "terminal_mapping",
            value: cmd,
            arguments: Some(&rest[cmd.len()..end]),
            line: self.line,
            column: self.column,
        });
        self.offset += end;
        self.column += rest[..end].chars().count();
        true
    }

    fn syntax_command(&mut self) -> bool {
        let rest = self.rest();
        let Some(cmd) = prefix(rest, &["syntax", "syn"]) else {
            return false;
        };
        let sub_at = cmd.len() + indent(&rest[cmd.len()..]);
        if sub_at == cmd.len() {
            return false;
        }
        let Some(sub) = prefix(&rest[sub_at..], &["match", "region", "keyword", "cluster"]) else {
            return false;
        };
        let sub_end = sub_at + sub.len();
        let group_at = sub_end + indent(&rest[sub_end..]);
        if group_at == sub_end {
            return false;
        }
        let group_len = rest[group_at..].bytes().take_while(|b| word(*b)).count();
        if group_len == 0 {
            return false;
        }
        let end = group_at + group_len;
        self.push("keyword", "syntax", self.column);
        self.push("identifier", sub, self.column + sub_at);
        self.push("identifier", &rest[group_at..end], self.column + group_at);
        self.offset += end;
        self.column += end;
        self.syntax_arguments();
        true
    }

    fn syntax_arguments(&mut self) {
        loop {
            let rest = self.rest();
            let before_break = indent(rest);
            let tail = &rest[before_break..];
            if let Some(next_line) = tail
                .strip_prefix("\r\n")
                .or_else(|| tail.strip_prefix('\n'))
            {
                let leading = indent(next_line);
                if next_line[leading..].starts_with('\\') {
                    self.offset += rest.len() - next_line.len() + leading + 1;
                    self.line += 1;
                    self.column = leading + 2;
                    self.push("line_continuation", "\\", self.column - 1);
                    continue;
                }
            }
            self.offset += before_break;
            self.column += before_break;
            if tail.is_empty() || tail.starts_with(['\r', '\n', '|']) {
                return;
            }
            let prefix_len = prefix(tail, &["start=", "end=", "skip="]).map_or(0, str::len);
            let body = &tail[prefix_len..];
            if body.chars().next().is_some_and(|ch| {
                !(ch.is_ascii() && (word(ch as u8) || space(ch as u8))) && !matches!(ch, '\\' | '|')
            }) {
                if let Some(end) = delimited_end(body, true) {
                    self.emit("regex", prefix_len + end);
                    continue;
                }
            }
            let mut chars = tail.char_indices().peekable();
            let mut end = 0;
            while let Some((at, ch)) = chars.next() {
                if ch == '|' || (ch.is_ascii() && space(ch as u8)) {
                    break;
                }
                end = at + ch.len_utf8();
                if ch == '\\' {
                    if let Some((i, next)) = chars.next_if(|(_, c)| !matches!(c, '\r' | '\n')) {
                        end = i + next.len_utf8();
                    }
                }
            }
            if end == 0 {
                return;
            }
            self.emit("identifier", end);
        }
    }
}

fn space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c)
}

fn indent(s: &str) -> usize {
    s.bytes().take_while(|b| matches!(b, b' ' | b'\t')).count()
}

fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn declaration(s: &str) -> bool {
    matches!(s, "var" | "const" | "final")
}

fn prefix<'p>(s: &str, choices: &[&'p str]) -> Option<&'p str> {
    choices.iter().copied().find(|choice| s.starts_with(choice))
}

fn scoped_variable(rest: &str) -> Option<(&'static str, usize)> {
    let b = rest.as_bytes();
    let (kind, start) = if b[0] == b'&' {
        if rest.starts_with("&l:") || rest.starts_with("&g:") {
            if b.get(3)
                .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
            {
                ("scoped_option_variable", 3)
            } else {
                ("option_variable", 1)
            }
        } else {
            ("option_variable", 1)
        }
    } else {
        if b.get(1) != Some(&b':') {
            return None;
        }
        let kind = match b[0] {
            b'v' => "special_variable",
            b's' => "script_local",
            b'b' => "buffer_local",
            b'w' => "window_local",
            b't' => "tab_local",
            b'g' => "global_variable",
            b'l' => "local_variable",
            b'a' => {
                if rest.starts_with("a:0") {
                    return Some((
                        "arg_variable",
                        2 + b[2..].iter().take_while(|c| **c == b'0').count(),
                    ));
                }
                if b.get(2).is_some_and(u8::is_ascii_digit) {
                    return Some(("arg_variable", 3));
                }
                "arg_variable"
            }
            _ => return None,
        };
        (kind, 2)
    };
    if !b
        .get(start)
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
    {
        return None;
    }
    let length = b[start..]
        .iter()
        .take_while(|&&c| word(c) || (kind == "global_variable" && c == b'#'))
        .count();
    Some((kind, start + length))
}

fn multi_operator(rest: &str) -> Option<&'static str> {
    let choices: &[&str] = match rest.as_bytes()[0] {
        b'=' => &["=~#", "=~?", "=~", "==#", "==?", "==", "=>?", "=>"],
        b'!' => &["!~#", "!~?", "!~", "!=#", "!=?", "!="],
        b'>' => &[">=#", ">=?", ">=", ">#", ">?"],
        b'<' => &["<=#", "<=?", "<=", "<#", "<?"],
        b'-' => &["->#", "->?", "->"],
        b'.' => &[".."],
        b'|' => &["||"],
        b'&' => &["&&"],
        b'?' => &["??"],
        _ => return None,
    };
    prefix(rest, choices)
}

fn quoted_end(rest: &str, interpolated: bool) -> usize {
    let quote_at = usize::from(interpolated);
    let quote = rest.as_bytes()[quote_at] as char;
    let mut depth: usize = 0;
    let mut chars = rest.char_indices().skip(quote_at + 1).peekable();
    while let Some((at, ch)) = chars.next() {
        if ch == '\\' && (interpolated || quote == '"') {
            chars.next();
        } else if interpolated && ch == '{' {
            depth += 1;
        } else if interpolated && ch == '}' {
            depth = depth.saturating_sub(1);
        } else if ch == quote && depth == 0 {
            if !interpolated && quote == '\'' && chars.next_if(|(_, c)| *c == '\'').is_some() {
                continue;
            }
            return at + 1;
        }
    }
    rest.len()
}

// Vim syntax patterns allow an escaped delimiter to close the pattern as a
// last resort; comparison regexes always require an unescaped closing slash.
fn delimited_end(s: &str, syntax: bool) -> Option<usize> {
    let mut chars = s.char_indices();
    let (_, delim) = chars.next()?;
    let mut fallback = None;
    while let Some((at, ch)) = chars.next() {
        match ch {
            '\r' | '\n' => break,
            '\\' => {
                let Some((next_at, escaped)) = chars.next() else {
                    break;
                };
                if matches!(escaped, '\r' | '\n') {
                    break;
                }
                if syntax && escaped == delim {
                    fallback = Some(next_at + escaped.len_utf8());
                }
            }
            _ if ch == delim => return Some(at + ch.len_utf8()),
            _ => (),
        }
    }
    fallback
}

fn ex_command(rest: &str) -> bool {
    fn starts_command(s: &str, word: &str) -> bool {
        s.strip_prefix(word)
            .is_some_and(|r| !r.starts_with(patterns::word_character))
    }
    let body = &rest[1..];
    if starts_command(body, "substitute") {
        return true;
    }
    if !body
        .as_bytes()
        .first()
        .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'$' | b'\''))
    {
        return false;
    }
    let address = &body[..body.find(['|', '\r', '\n']).unwrap_or(body.len())];
    for (at, c) in address.char_indices() {
        if matches!(c, ' ' | '\t') {
            let tail = &address[at + 1..];
            if starts_command(tail, "sort") || starts_command(tail, "substitute") {
                return true;
            }
        }
    }
    false
}

// Both Ex commands and mappings allow escaped pipes in their arguments.
// Mappings additionally accept CTRL-V as an escape.
fn command_tail(rest: &str, mapping: bool) -> usize {
    let mut chars = rest.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if matches!(c, '|' | '\r' | '\n') {
            return at;
        }
        if c == '\\' || (mapping && c == '\x16') {
            chars.next_if(|(_, c)| !matches!(c, '\r' | '\n'));
        }
    }
    rest.len()
}
