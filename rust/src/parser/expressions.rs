use super::*;

fn named(kind: &str, token: Token<'_>) -> Value {
    json!({"type": kind, "name": token.value, "line": token.line, "column": token.column})
}

fn literal(token: Token<'_>) -> Value {
    json!({
        "type": "literal",
        "value": token.value,
        "token_type": token.kind,
        "line": token.line,
        "column": token.column,
    })
}

fn precedence(op: &str) -> u8 {
    match op {
        ".." => 1,
        "||" => 2,
        "&&" => 3,
        "+" | "-" => 5,
        "*" | "/" | "%" => 6,
        "." => 7,
        "!" => 8,
        _ => match op.trim_end_matches(['#', '?']) {
            "==" | "!=" | ">=" | "<=" | ">" | "<" | "=~" | "!~" => 4,
            _ => 0,
        },
    }
}

fn opens_call(token: Token<'_>) -> bool {
    token.kind == "paren_open" || (token.kind == "builtin_funcs" && token.value.ends_with('('))
}

impl<'a> Parser<'a> {
    pub(super) fn parse_expression(&mut self) -> Value {
        self.nest(Self::expression)
    }

    fn expression(&mut self) -> Value {
        if self.current().is_some_and(|t| {
            t.kind == "keyword"
                && matches!(
                    t.value,
                    "return" | "endif" | "endwhile" | "endfor" | "endfunction" | "endfunc"
                )
        }) {
            return Value::Null;
        }
        if let Some(first) = self.current().filter(|t| t.kind == "string") {
            if self
                .peek(1)
                .is_some_and(|t| matches!(t.kind, "line_continuation" | "identifier"))
            {
                let mut value = first.value.to_owned();
                while self
                    .peek(1)
                    .is_some_and(|t| matches!(t.kind, "line_continuation" | "identifier"))
                {
                    let token = self.advance().unwrap();
                    if token.value.ends_with(['\'', '"']) {
                        return json!({
                            "type": "literal",
                            "value": value,
                            "token_type": "string",
                            "line": token.line,
                            "column": token.column,
                        });
                    }
                    value.push_str(self.current().unwrap().value);
                }
            }
        }

        let expr = self.parse_binary_expression(0);
        if (self.at("question_mark") && !self.peek(1).is_some_and(|t| t.kind == "question_mark"))
            || (self.at("operator") && self.value("?"))
        {
            self.advance();
            while self.current().is_some() && !self.value(":") {
                self.advance();
            }
            self.advance();
            self.parse_expression();
        }
        expr
    }

    fn parse_binary_expression(&mut self, minimum: u8) -> Value {
        let mut left = self.parse_unary_expression();
        let mut operators = 0;
        loop {
            if self.at("comment") {
                let mut following = self.pos;
                while self
                    .tokens
                    .get(following)
                    .is_some_and(|t| t.kind == "comment")
                {
                    following += 1;
                }
                if self
                    .tokens
                    .get(following)
                    .is_some_and(|t| t.kind == "operator")
                {
                    self.pos = following;
                }
            }
            if self.at("whitespace") && self.peek(1).is_some_and(|t| t.kind == "operator") {
                self.advance();
            }
            let Some(token) = self
                .current()
                .filter(|t| t.kind == "operator" && t.value != "|")
            else {
                break;
            };
            let combined = matches!(token.value, "<" | ">" | "=" | "!")
                && self
                    .peek(1)
                    .is_some_and(|t| t.kind == "operator" && t.value == "=");
            let op = if combined {
                self.advance();
                self.advance();
                match token.value {
                    "<" => "<=",
                    ">" => ">=",
                    "=" => "==",
                    _ => "!=",
                }
            } else {
                token.value
            };
            let binding = precedence(op);
            if binding < minimum {
                if combined {
                    continue;
                }
                break;
            }
            if operators == MAX_NESTING {
                return self.nesting_limit();
            }
            operators += 1;
            if !combined {
                self.advance();
            }
            let kind = if op == "."
                && (left["type"] == "command_arg_placeholder"
                    || self
                        .peek(1)
                        .is_some_and(|t| t.kind == "command_arg_placeholder"))
            {
                "command_concat_expression"
            } else {
                "binary_expression"
            };
            let right = self.parse_binary_expression(binding + 1);
            let mut node =
                json!({"type": kind, "operator": op, "line": token.line, "column": token.column});
            node["left"] = left;
            node["right"] = right;
            left = node;
        }
        left
    }

    fn parse_unary_expression(&mut self) -> Value {
        self.nest(Self::unary_expression)
    }

    fn unary_expression(&mut self) -> Value {
        let Some(token) = self.current() else {
            return Value::Null;
        };
        if token.value == "<"
            && self
                .peek(1)
                .is_some_and(|t| matches!(t.kind, "type" | "identifier"))
        {
            self.advance();
            let cast_type = self.parse_type();
            if self.value(">") {
                self.advance();
            } else {
                self.error_at("Expected > after cast type", Some(token));
            }
            return json!({
                "type": "cast_expression",
                "cast_type": cast_type,
                "operand": self.parse_unary_expression(),
                "line": token.line,
                "column": token.column,
            });
        }
        if token.kind == "operator" && matches!(token.value, "!" | "-" | "+") {
            self.advance();
            return json!({
                "type": "unary_expression",
                "operator": token.value,
                "operand": self.parse_unary_expression(),
                "line": token.line,
                "column": token.column,
            });
        }
        self.parse_primary_expression()
    }

    pub(super) fn parse_primary_expression(&mut self) -> Value {
        let Some(token) = self.current() else {
            return Value::Null;
        };
        let line = token.line;
        let column = token.column;
        let name = token.value;
        let expr = match token.kind {
            "command_arg_placeholder" => {
                self.advance();
                json!({"type": token.kind, "value": name, "line": line, "column": column})
            }
            "keyword" => match name {
                "map" | "nmap" | "imap" | "vmap" | "xmap" | "noremap" | "nnoremap" | "inoremap"
                | "vnoremap" | "xnoremap" | "cnoremap" | "cmap" => {
                    if self.peek(1).is_some_and(|t| t.kind == "paren_open") {
                        self.parse_builtin_function_call();
                        Value::Null
                    } else {
                        self.advance();
                        return named("identifier", token);
                    }
                }
                "type" if self.peek(1).is_some_and(|t| t.kind == "paren_open") => {
                    return self.parse_builtin_function_call()
                }
                "function" => {
                    self.advance();
                    if self.at("paren_open") {
                        self.parse_function_reference(token)
                    } else {
                        named("identifier", token)
                    }
                }
                "call" if self.peek(1).is_some_and(|t| t.kind == "paren_open") => {
                    self.advance();
                    self.parse_function_call(name, line, column)
                }
                "source" | "command" | "call" => {
                    self.advance();
                    named("identifier", token)
                }
                "return" | "elseif" => {
                    self.advance();
                    Value::Null
                }
                _ => {
                    self.error(format!("Unexpected keyword in expression: {name}"));
                    self.advance();
                    return Value::Null;
                }
            },
            "number" | "string" => {
                self.advance();
                let mut value = literal(token);
                if token.kind == "string" {
                    value["raw_value"] = json!(name);
                }
                value
            }
            "script_local" | "buffer_local" | "window_local" | "tab_local" => {
                self.advance();
                if self.at("paren_open") {
                    return self.parse_function_call(name, line, column);
                }
                named(token.kind, token)
            }
            "option_variable"
            | "scoped_option_variable"
            | "special_variable"
            | "global_variable"
            | "environment_variable"
            | "arg_variable"
            | "local_variable"
            | "namespace_prefix" => {
                self.advance();
                named(token.kind, token)
            }
            "identifier"
                if matches!(
                    name,
                    "has" | "exists" | "empty" | "get" | "type" | "map" | "copy"
                ) =>
            {
                self.parse_builtin_function_call()
            }
            "identifier" | "vimfuncs" => {
                self.advance();
                if self.at("paren_open") {
                    self.parse_function_call(name, line, column)
                } else {
                    named(token.kind, token)
                }
            }
            "paren_open" => {
                if self.is_lambda_expression() {
                    return self.parse_lambda_expression(line, column);
                }
                self.advance();
                let mut value = self.parse_expression();
                if self.at("comma") {
                    let mut elements = vec![value];
                    while self.at("comma") {
                        self.advance();
                        if self.at("paren_close") {
                            break;
                        }
                        elements.push(self.parse_expression());
                    }
                    value = json!({
                        "type": "tuple_literal",
                        "elements": elements,
                        "line": line,
                        "column": column,
                    });
                }
                self.expect("paren_close");
                value
            }
            "bracket_open" => self.parse_list_literal(line, column),
            "brace_open" => self.parse_vim_lambda_or_dict(line, column),
            "backslash" | "line_continuation" => {
                self.advance();
                self.parse_expression()
            }
            "register_access" => {
                self.advance();
                json!({"type": "register_access", "register": &name[1..], "line": line, "column": column})
            }
            "interpolated_string" => {
                self.advance();
                json!({"type": "interpolated_string", "value": name})
            }
            "builtin_funcs" => self.parse_builtin_function_call(),
            "type" => {
                self.advance();
                named("identifier", token)
            }
            "colon" | "operator" | "silent_bang" | "question_mark" | "comment"
            | "compound_operator" | "bracket_close" => {
                self.advance();
                Value::Null
            }
            _ => {
                self.error(format!(
                    "Unexpected token in expression: {} | {name}",
                    token.kind
                ));
                self.advance();
                return Value::Null;
            }
        };
        self.parse_postfix_expression(expr)
    }

    pub(super) fn parse_postfix_expression(&mut self, mut expr: Value) -> Value {
        if expr.is_null() {
            return expr;
        }
        // The reference AST carries the last index into an omitted start in a chained slice.
        let mut index = Value::Null;
        let mut suffixes = 0;
        while let Some(token) = self.current() {
            let mut node = match (token.kind, token.value) {
                ("operator", ".") => {
                    let Some(property) = self
                        .peek(1)
                        .filter(|p| matches!(p.kind, "identifier" | "keyword"))
                    else {
                        break;
                    };
                    if !matches!(
                        expr["type"].as_str(),
                        Some(
                            "identifier"
                                | "global_variable"
                                | "script_local"
                                | "namespace_prefix"
                                | "arg_variable"
                                | "buffer_local"
                                | "window_local"
                                | "tab_local"
                                | "local_variable"
                                | "property_access"
                                | "indexed_access"
                                | "cast_expression"
                                | "call_expression"
                                | "method_call"
                        )
                    ) {
                        break;
                    }
                    self.advance();
                    self.advance();
                    json!({"type": "property_access", "object": null, "property": property.value})
                }
                ("operator", "->") => {
                    self.advance();
                    if self.at("line_continuation") {
                        self.advance();
                    }
                    let name = if let Some(method) =
                        self.current().filter(|t| t.kind == "builtin_funcs")
                    {
                        self.parse_builtin_function_call();
                        method.value.strip_suffix('(').unwrap_or(method.value)
                    } else if let Some(method) = self.current().filter(|t| {
                        matches!(t.kind, "identifier" | "type")
                            || (t.kind == "keyword"
                                && self.peek(1).is_some_and(|n| n.kind == "paren_open"))
                    }) {
                        self.advance();
                        if self.at("paren_open") {
                            self.advance();
                            self.consume_call_arguments();
                        }
                        method.value
                    } else {
                        self.error("Expected method name after '->'");
                        break;
                    };
                    json!({"type": "method_call", "object": null, "method": name, "arguments": []})
                }
                ("bracket_open", _) => {
                    if self
                        .tokens
                        .get(self.pos.wrapping_sub(1))
                        .is_none_or(|prev| prev.line != token.line)
                    {
                        break;
                    }
                    self.advance();
                    if !self.at("colon") {
                        index = self.parse_expression();
                    }
                    let mut end = Value::Null;
                    if self.at("colon") {
                        self.advance();
                        end = if let Some(close) =
                            self.current().filter(|t| t.kind == "bracket_close")
                        {
                            json!({
                                "type": "implicit_end_index",
                                "value": null,
                                "line": close.line,
                                "column": close.column,
                            })
                        } else {
                            self.parse_expression()
                        };
                    } else {
                        while self.at("comma") {
                            self.advance();
                            self.parse_expression();
                        }
                    }
                    self.expect("bracket_close");
                    if end.is_null() {
                        json!({"type": "indexed_access", "object": null, "index": index})
                    } else {
                        json!({
                            "type": "slice_access",
                            "object": null,
                            "start_index": index,
                            "end_index": end,
                        })
                    }
                }
                ("paren_open", _) => {
                    if self
                        .tokens
                        .get(self.pos.wrapping_sub(1))
                        .is_none_or(|prev| prev.line != token.line)
                    {
                        break;
                    }
                    self.advance();
                    let mut arguments = Vec::new();
                    while !self.at("paren_close") && self.current().is_some() {
                        let argument = self.parse_expression();
                        if !argument.is_null() {
                            arguments.push(argument);
                        }
                        if !self.at("comma") {
                            break;
                        }
                        self.advance();
                    }
                    self.expect("paren_close");
                    json!({"type": "call_expression", "callee": null, "arguments": arguments})
                }
                _ => break,
            };
            if suffixes == MAX_NESTING {
                return self.nesting_limit();
            }
            suffixes += 1;
            let key = if token.kind == "paren_open" {
                "callee"
            } else {
                "object"
            };
            node[key] = expr;
            node["line"] = json!(token.line);
            node["column"] = json!(token.column);
            expr = node;
        }
        expr
    }

    fn parse_function_reference(&mut self, token: Token<'a>) -> Value {
        self.advance();
        let mut reference =
            json!({"type": "function_reference", "line": token.line, "column": token.column});
        let mut arguments = Vec::new();
        let mut has_arguments = false;
        match self.current().map(|t| t.kind) {
            Some("brace_open") => {
                reference["function_body"] = self.parse_vim_lambda(token.line, token.column)
            }
            Some("option_variable") => {
                reference["function_body"] = json!(self.advance().unwrap().value)
            }
            None | Some("paren_close" | "comma") => {
                self.error("Expected function name in function()")
            }
            _ => {
                let mut name = self.parse_expression();
                reference["function_name"] = if name["token_type"] == "string" {
                    name["value"].take()
                } else {
                    name
                };
                has_arguments = true;
            }
        }
        while self.at("comma") {
            self.advance();
            arguments.push(self.parse_expression());
            has_arguments = true;
        }
        if has_arguments {
            reference["arguments"] = Value::Array(arguments);
        }
        self.expect("paren_close");
        reference
    }

    pub(super) fn consume_call_arguments(&mut self) {
        let mut depth = 1;
        while let Some(token) = self.advance() {
            if opens_call(token) {
                depth += 1;
            }
            if token.kind == "paren_close" {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
        }
    }

    pub(super) fn parse_builtin_function_call(&mut self) -> Value {
        let Some(token) = self.advance() else {
            return Value::Null;
        };
        if token.value.ends_with('(') {
            self.consume_call_arguments();
        } else if self.at("paren_open") {
            self.advance();
            self.consume_call_arguments();
        }
        named(
            if token.value == "filter(" {
                "filter_command"
            } else {
                "builtin_function_call"
            },
            token,
        )
    }

    pub(super) fn parse_function_call(&mut self, name: &str, line: usize, column: usize) -> Value {
        self.expect("paren_open");
        self.consume_call_arguments();
        json!({"type": "function_call", "name": name, "arguments": [], "line": line, "column": column})
    }

    fn is_lambda_expression(&self) -> bool {
        let mut index = self.pos + 1;
        let mut depth = 1;
        while let Some(&t) = self.tokens.get(index) {
            if opens_call(t) {
                depth += 1;
            }
            if t.kind == "paren_close" {
                depth -= 1;
            }
            index += 1;
            if depth == 0 {
                break;
            }
        }
        if depth != 0 {
            return false;
        }
        if self.tokens.get(index).is_some_and(|t| t.value == "=>") {
            return true;
        }
        if !self.tokens.get(index).is_some_and(|t| t.kind == "colon") {
            return false;
        }
        index += 1;
        if !self
            .tokens
            .get(index)
            .is_some_and(|t| matches!(t.kind, "identifier" | "type"))
        {
            return false;
        }
        index += 1;
        if self.tokens.get(index).is_some_and(|t| t.value == "<") {
            let mut nesting = 0;
            while let Some(t) = self.tokens.get(index) {
                if t.value == "<" {
                    nesting += 1;
                }
                if t.value == ">" {
                    nesting -= 1;
                }
                index += 1;
                if nesting == 0 {
                    break;
                }
            }
        }
        self.tokens.get(index).is_some_and(|t| t.value == "=>")
    }

    fn parse_vim_lambda(&mut self, line: usize, column: usize) -> Value {
        self.advance();
        let mut params = Vec::new();
        if !self.value("->") {
            loop {
                let Some(token) = self.current().filter(|t| {
                    matches!(t.kind, "identifier" | "local_variable" | "global_variable")
                }) else {
                    self.error(if params.is_empty() {
                        "Expected parameter name or '->' in lambda function"
                    } else {
                        "Expected parameter name after comma in lambda function"
                    });
                    break;
                };
                params.push(named("parameter", token));
                self.advance();
                if !self.at("comma") {
                    break;
                }
                self.advance();
            }
        }
        if self.value("->") {
            self.advance();
        } else {
            self.error("Expected '->' in lambda function");
        }
        let body = self.parse_expression();
        if self.at("brace_close") {
            self.advance();
        } else {
            self.error("Expected closing brace for lambda function");
        }
        json!({"type": "vim_lambda", "params": params, "body": body, "line": line, "column": column})
    }

    fn parse_lambda_expression(&mut self, line: usize, column: usize) -> Value {
        self.expect("paren_open");
        let mut params = Vec::new();
        if !self.at("paren_close") {
            loop {
                let Some(token) = self.current().filter(|t| t.kind == "identifier") else {
                    self.error("Expected parameter name in lambda expression");
                    break;
                };
                self.advance();
                let mut param = named("parameter", token);
                param["param_type"] = if self.at("colon") {
                    self.advance();
                    self.parse_type()
                } else {
                    Value::Null
                };
                if self.at("operator") && self.value("=") {
                    self.advance();
                    param["default"] = self.parse_expression();
                }
                params.push(param);
                if !self.at("comma") {
                    break;
                }
                self.advance();
            }
        }
        self.expect("paren_close");
        let return_type = if self.at("colon") {
            self.advance();
            self.parse_type()
        } else {
            Value::Null
        };
        let body = if self.value("=>") {
            self.advance();
            if self.at("brace_open") {
                self.advance();
                let mut depth = 1;
                let mut statements = Vec::new();
                while let Some(token) = self.current() {
                    match token.kind {
                        "brace_open" => depth += 1,
                        "brace_close" => {
                            depth -= 1;
                            if depth == 0 {
                                self.advance();
                                break;
                            }
                        }
                        _ => (),
                    }
                    let start = self.pos;
                    let stmt = self.parse_statement();
                    if !stmt.is_null() {
                        statements.push(stmt);
                    }
                    if self.pos == start {
                        self.advance();
                    }
                }
                json!({"type": "block_expression", "statements": statements, "line": line, "column": column})
            } else {
                self.parse_expression()
            }
        } else {
            self.error("Expected '=>' in lambda expression");
            Value::Null
        };
        json!({
            "type": "lambda_expression",
            "params": params,
            "return_type": return_type,
            "body": body,
            "line": line,
            "column": column,
        })
    }

    pub(super) fn parse_vim_lambda_or_dict(&mut self, line: usize, column: usize) -> Value {
        // In legacy Vim a brace introduces either a dictionary or a lambda.
        // A colon ends the candidate parameter list, while an arrow selects a lambda.
        let lambda = self.tokens[self.pos + 1..]
            .iter()
            .take_while(|t| !matches!(t.kind, "brace_close" | "colon"))
            .any(|t| t.kind == "operator" && t.value == "->");
        if lambda {
            self.parse_vim_lambda(line, column)
        } else {
            self.parse_dict_literal(line, column)
        }
    }

    pub(super) fn parse_dict_literal(&mut self, line: usize, column: usize) -> Value {
        self.advance();
        let mut entries = Vec::new();
        loop {
            while self.current().is_some_and(|t| {
                matches!(
                    t.kind,
                    "backslash" | "whitespace" | "line_continuation" | "comment"
                )
            }) {
                self.advance();
            }
            let Some(token) = self.current().filter(|t| t.kind != "brace_close") else {
                break;
            };
            let inline_colon = token.kind == "namespace_prefix";
            let key = if inline_colon {
                self.advance();
                json!(token.value.trim_end_matches(':'))
            } else if matches!(token.kind, "string" | "identifier" | "keyword" | "type") {
                self.advance();
                json!(token.value)
            } else {
                self.error(format!(
                    "Expected string or identifier as dictionary key {}",
                    token_inspect(Some(token))
                ));
                while self
                    .current()
                    .is_some_and(|t| !matches!(t.kind, "colon" | "brace_close"))
                {
                    self.advance();
                }
                if !self.at("colon") {
                    break;
                }
                Value::Null
            };
            while self.at("whitespace") {
                self.advance();
            }
            if self.at("colon") {
                self.advance();
            } else if !inline_colon {
                self.error("Expected colon after dictionary key");
            }
            while self.at("whitespace") {
                self.advance();
            }
            let value = if self.at("brace_open") {
                self.nest(|p| p.parse_vim_lambda_or_dict(line, column))
            } else {
                self.parse_expression()
            };
            entries.push(json!({"key": key, "value": value}));
            while self.at("whitespace") {
                self.advance();
            }
            if self.at("comma") {
                self.advance();
            } else {
                while self.current().is_some_and(|t| {
                    matches!(t.kind, "backslash" | "whitespace" | "line_continuation")
                }) {
                    self.advance();
                }
                if self.current().is_some() && !self.at("brace_close") {
                    self.error("Expected comma or closing brace after dictionary entry");
                }
                break;
            }
        }
        if self.at("brace_close") {
            self.advance();
        } else {
            self.error("Expected closing brace for dictionary");
        }
        json!({"type": "dict_literal", "entries": entries, "line": line, "column": column})
    }

    pub(super) fn parse_list_literal(&mut self, line: usize, column: usize) -> Value {
        self.advance();
        let mut elements = Vec::new();
        if self.at("bracket_close") {
            self.advance();
            return json!({"type": "list_literal", "elements": elements, "line": line, "column": column});
        }
        while let Some(token) = self.current() {
            if matches!(token.kind, "backslash" | "line_continuation" | "comment") {
                self.advance();
                while self.at("whitespace") {
                    self.advance();
                }
                continue;
            }
            if token.kind == "bracket_close" {
                self.advance();
                break;
            }
            let element = self.parse_expression();
            if !element.is_null() {
                elements.push(element);
            }
            if self.at("bracket_close") {
                self.advance();
                break;
            }
            // A missing comma recovers by skipping one token in the reference parser.
            self.advance();
        }
        let list =
            json!({"type": "list_literal", "elements": elements, "line": line, "column": column});
        if let Some(open) = self.current().filter(|t| t.kind == "bracket_open") {
            let right = self.nest(|p| p.parse_list_literal(open.line, open.column));
            json!({
                "type": "list_concat_expression",
                "left": list,
                "right": right,
                "line": line,
                "column": column,
            })
        } else {
            list
        }
    }

    pub(super) fn parse_string(&mut self) -> Value {
        let mut left = self.parse_primary_term();
        let mut operators = 0;
        while let Some(token) = self
            .current()
            .filter(|t| t.kind == "operator" && matches!(t.value, "." | ".."))
        {
            self.advance();
            if operators == MAX_NESTING {
                return self.nesting_limit();
            }
            operators += 1;
            let op = if token.value == "."
                && self
                    .peek(1)
                    .is_some_and(|t| t.kind == "operator" && t.value == ".")
            {
                self.advance();
                ".."
            } else {
                token.value
            };
            let right = self.parse_primary_term();
            let mut concat = json!({
                "type": "string_concatenation",
                "operator": op,
                "line": token.line,
                "column": token.column,
            });
            concat["left"] = left;
            concat["right"] = right;
            left = concat;
        }
        left
    }

    fn parse_primary_term(&mut self) -> Value {
        let Some(token) = self.current() else {
            return Value::Null;
        };
        match token.kind {
            "string" => {
                self.advance();
                literal(token)
            }
            "identifier" | "global_variable" | "script_local" | "arg_variable"
            | "local_variable" | "buffer_local" | "window_local" | "tab_local" => {
                self.advance();
                named(token.kind, token)
            }
            "paren_open" => {
                self.advance();
                let expr = self.parse_expression();
                self.expect("paren_close");
                expr
            }
            "function" => self.parse_function_call(token.value, token.line, token.column),
            _ => self.parse_expression(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenize;

    #[test]
    fn keeps_precedence_and_postfix_positions() {
        let source = "obj.field[1:]->map() .. 1 + 2 * 3";
        let mut parser = Parser::new(tokenize(source), source);
        let expr = parser.parse_expression();
        assert_eq!(expr["operator"], "..");
        assert_eq!(expr["left"]["method"], "map");
        assert_eq!(expr["left"]["column"], 14);
        let slice = &expr["left"]["object"];
        assert_eq!(slice["object"]["property"], "field");
        assert_eq!(slice["start_index"]["value"], "1");
        assert_eq!(slice["end_index"]["type"], "implicit_end_index");
        assert_eq!(expr["right"]["operator"], "+");
        assert_eq!(expr["right"]["right"]["operator"], "*");
        assert!(parser.errors.is_empty());
    }

    #[test]
    fn recognizes_typed_lambdas_with_nested_defaults_and_return_types() {
        let source = "(x = [1, 2], flag: bool = false): list<string> => x";
        let mut parser = Parser::new(tokenize(source), source);
        let expr = parser.parse_expression();
        assert_eq!(expr["type"], "lambda_expression");
        assert_eq!(expr["params"][0]["default"]["elements"][1]["value"], "2");
        assert_eq!(expr["params"][1]["param_type"], "bool");
        assert_eq!(expr["params"][1]["default"]["name"], "false");
        assert_eq!(expr["return_type"]["inner_type"], "string");
        assert_eq!(expr["body"]["name"], "x");
        assert!(parser.errors.is_empty());
    }

    #[test]
    fn excessive_nesting_and_long_chains_report_a_diagnostic() {
        let cases = [
            format!("{}v{}", "(".repeat(160), ")".repeat(160)),
            format!("{}v", "v + ".repeat(160)),
            format!("{}v", "object.".repeat(160)),
            format!("{}v{}", "{key: ".repeat(160), "}".repeat(160)),
        ];
        for source in &cases {
            let result = crate::parse_initializer(source);
            assert_eq!(
                result["errors"][0]["message"],
                "Parser nesting limit exceeded"
            );
            assert_eq!(result["errors"][0]["line"], 1);
        }
    }

    #[test]
    fn chained_slice_preserves_the_reference_start_index() {
        let source = "rows[1][:3]";
        let mut parser = Parser::new(tokenize(source), source);
        let expr = parser.parse_expression();
        assert_eq!(expr["start_index"], expr["object"]["index"]);
        assert_eq!(expr["end_index"]["value"], "3");
        assert!(parser.errors.is_empty());
    }

    #[test]
    fn reports_malformed_dictionary_entries_in_order() {
        let source = "{3: 1, two:}";
        let mut parser = Parser::new(tokenize(source), source);
        let expr = parser.parse_expression();
        assert_eq!(expr["entries"][0]["key"], Value::Null);
        assert_eq!(expr["entries"][1]["key"], "two");
        assert_eq!(parser.errors.len(), 3);
        assert_eq!(parser.errors[0]["column"], 2);
        assert_eq!(
            parser.errors[1]["message"],
            "Unexpected token in expression: brace_close | }"
        );
        assert_eq!(
            parser.errors[2]["message"],
            "Expected closing brace for dictionary"
        );
    }
}
