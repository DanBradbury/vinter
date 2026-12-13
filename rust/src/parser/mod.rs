//! Recursive-descent parser for Vim9 and legacy Vimscript.
use crate::{tokenize, Token};
use serde_json::{json, Value};

mod commands;
mod expressions;
mod statements;

/// Parse a complete script, including any recoverable parser diagnostics.
pub fn parse(source: &str) -> Value {
    let mut parser = Parser::new(tokenize(source), source);
    let ast = parser.parse_program();
    Value::Object(
        [
            ("ast".into(), ast),
            ("errors".into(), Value::Array(parser.errors)),
            ("warnings".into(), Value::Array(parser.warnings)),
        ]
        .into_iter()
        .collect(),
    )
}

/// Parse one initializer expression, as used by variable declarations.
pub fn parse_initializer(source: &str) -> Value {
    let mut parser = Parser::new(tokenize(source), source);
    let expression = parser.parse_expression();
    Value::Object(
        [
            ("expression".into(), expression),
            ("errors".into(), Value::Array(parser.errors)),
        ]
        .into_iter()
        .collect(),
    )
}

// Bound recursive descent so malformed editor buffers produce a diagnostic.
const MAX_NESTING: usize = 128;

struct Parser<'a> {
    depth: usize,
    truncated: bool,
    tokens: Vec<Token<'a>>,
    source: &'a str,
    pos: usize,
    errors: Vec<Value>,
    warnings: Vec<Value>,
}

fn token_node(token: Option<Token<'_>>) -> Value {
    let Some(t) = token else { return Value::Null };
    let mut node = json!({"type":t.kind, "value":t.value, "line":t.line, "column":t.column});
    if let Some(arguments) = t.arguments {
        node["arguments"] = json!(arguments);
    }
    node
}

fn token_inspect(token: Option<Token<'_>>) -> String {
    let Some(t) = token else { return "nil".into() };
    let mut parts = vec![
        format!(":type=>:{}", t.kind),
        format!(":value=>{}", json!(t.value)),
    ];
    if let Some(args) = t.arguments {
        parts.push(format!(":arguments=>{}", json!(args)));
    }
    parts.push(format!(":line=>{}", t.line));
    parts.push(format!(":column=>{}", t.column));
    format!("{{{}}}", parts.join(", "))
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token<'a>>, source: &'a str) -> Self {
        Self {
            tokens,
            source,
            depth: 0,
            truncated: false,
            pos: 0,
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    fn nest(&mut self, parse: impl FnOnce(&mut Self) -> Value) -> Value {
        if self.depth >= MAX_NESTING {
            return self.nesting_limit();
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn nesting_limit(&mut self) -> Value {
        self.error("Parser nesting limit exceeded");
        self.truncated = true;
        self.pos = self.tokens.len();
        Value::Null
    }

    fn current(&self) -> Option<Token<'a>> {
        self.peek(0)
    }
    fn peek(&self, offset: usize) -> Option<Token<'a>> {
        self.tokens.get(self.pos + offset).copied()
    }
    fn advance(&mut self) -> Option<Token<'a>> {
        let token = self.current()?;
        self.pos += 1;
        Some(token)
    }
    fn at(&self, kind: &str) -> bool {
        self.current().is_some_and(|t| t.kind == kind)
    }
    fn value(&self, value: &str) -> bool {
        self.current().is_some_and(|t| t.value == value)
    }

    fn expect(&mut self, kind: &str) -> Option<Token<'a>> {
        if self.at(kind) {
            return self.advance();
        }
        if self.truncated {
            return None;
        }
        let current = self.current();
        let (line, column, found) =
            current.map_or((0, 0, "end of input"), |t| (t.line, t.column, t.kind));
        let context = current.map(|_| {
            let text: String = self
                .tokens
                .iter()
                .filter(|t| t.line == line)
                .map(|t| t.value)
                .collect();
            format!("Line content: {text}")
        });
        let mut message =
            format!("Expected {kind} but found {found}, at line {line}, column {column}");
        if let Some(text) = &context {
            message.push('\n');
            message.push_str(text);
        }
        self.errors.push(json!({"message":message,"position":self.pos,"line":line,"column":column,"line_content":context}));
        None
    }

    fn error_at(&mut self, message: impl Into<String>, token: Option<Token<'a>>) {
        if self.truncated {
            return;
        }
        let (line, column) = token.map_or((0, 0), |t| (t.line, t.column));
        self.errors.push(
            json!({"message":message.into(),"position":self.pos,"line":line,"column":column}),
        );
    }

    fn error(&mut self, message: impl Into<String>) {
        self.error_at(message, self.current());
    }

    fn expect_keyword(&mut self, value: &str) -> bool {
        if self.at("keyword") && self.value(value) {
            self.advance();
            true
        } else {
            self.error(format!("Expected '{value}' keyword"));
            false
        }
    }

    fn parse_body_until(&mut self, ends: &[&str]) -> Vec<Value> {
        let mut body = Vec::new();
        while let Some(token) = self.current() {
            if token.kind == "keyword" && ends.contains(&token.value) {
                break;
            }
            let start = self.pos;
            let statement = self.parse_statement();
            if !statement.is_null() {
                body.push(statement);
            }
            if self.pos == start {
                self.error(format!("Unexpected token: {}", token.value));
                self.advance();
            }
        }
        body
    }

    fn expect_end_keyword(&mut self, ends: &[&str]) -> bool {
        if self
            .current()
            .is_some_and(|t| t.kind == "keyword" && ends.contains(&t.value))
        {
            self.advance();
            return true;
        }
        if self.current().is_some() {
            self.error(format!("Expected {} to close block", ends.join(" or ")));
        }
        false
    }

    fn parse_loop_variables(&mut self) -> Vec<Value> {
        let mut vars = Vec::new();
        loop {
            if !self.current().is_some_and(|t| {
                matches!(
                    t.kind,
                    "identifier" | "local_variable" | "global_variable" | "script_local"
                )
            }) {
                self.error("Expected identifier in for loop variables");
                break;
            }
            let mut var = token_node(self.advance());
            if self.at("colon") {
                self.advance();
                var["var_type"] = self.parse_type();
            }
            vars.push(var);
            if !self.at("comma") {
                break;
            }
            self.advance();
        }
        vars
    }
    fn expect_in_keyword(&mut self) {
        if self.at("identifier") && self.value("in") {
            self.advance();
        } else {
            self.error("Expected 'in' after for loop variables");
        }
    }
    fn parse_program(&mut self) -> Value {
        let mut statements = Vec::new();
        if self.at("keyword") && self.value("vim9script") {
            self.advance();
            statements.push(json!({"type":"vim9script_declaration"}));
        }
        statements.extend(self.parse_body_until(&[]));
        let mut program = json!({"type":"program"});
        program["body"] = Value::Array(statements);
        program
    }
}
