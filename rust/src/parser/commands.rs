use super::*;

fn variable_kind(kind: &str) -> bool {
    matches!(
        kind,
        "identifier"
            | "global_variable"
            | "script_local"
            | "buffer_local"
            | "window_local"
            | "tab_local"
            | "arg_variable"
            | "option_variable"
            | "special_variable"
            | "local_variable"
    )
}

fn variable_target(token: Token<'_>, kind: &str, name: &str) -> Value {
    json!({"type": kind, "name": name, "line": token.line, "column": token.column})
}

fn continuation(token: Token<'_>) -> bool {
    matches!(token.kind, "backslash" | "line_continuation")
}

fn trim_command_argument(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_ascii_whitespace() || c == '\0')
}

impl<'a> Parser<'a> {
    pub(super) fn parse_mapping_statement(&mut self) -> Value {
        let cmd = self.advance().unwrap();
        let mut options = Vec::new();
        while let Some(t) = self.current().filter(|t| {
            matches!(t.kind, "identifier" | "special_key")
                && t.value.starts_with('<')
                && t.value.ends_with('>')
        }) {
            options.push(t.value);
            self.advance();
        }
        let key = self.advance().map(|t| t.value);
        let mut target = String::new();
        while let Some(t) = self.current() {
            if t.kind == "comment"
                || (t.kind == "whitespace" && trim_command_argument(t.value).is_empty())
                || (t.value == "\n" && !target.ends_with('\\'))
            {
                break;
            }
            target.push_str(t.value);
            self.advance();
        }
        json!({"type":"mapping_statement","command":cmd.value,"options":options,"key_sequence":key,
               "target":target,"line":cmd.line,"column":cmd.column})
    }

    pub(super) fn parse_command_line_call(&mut self) -> Value {
        let token = self.advance().unwrap();
        let mut command = token.value.strip_prefix(':').unwrap_or(token.value);
        if command.is_empty() && self.current().is_some_and(|t| t.line == token.line) {
            command = self.advance().unwrap().value;
        }
        if command == "$" || (!command.is_empty() && command.bytes().all(|b| b.is_ascii_digit())) {
            return json!({"type":"range_command","range":command,"line":token.line,"column":token.column});
        }
        let mut args = Vec::new();
        let mut argument_line = token.line;
        let mut escaped = false;
        while let Some(t) = self.current() {
            if t.line != argument_line {
                if !continuation(t) {
                    break;
                }
                argument_line = t.line;
                self.advance();
                escaped = false;
                continue;
            }
            if t.value == "|" && !escaped {
                break;
            }
            escaped = t.kind == "backslash" && !escaped;
            args.push(t.value);
            self.advance();
        }
        json!({"type":"command_line_call","command":command,"arguments":args,
               "line":token.line,"column":token.column})
    }

    fn command_property(&mut self, object: Value, message: &str) -> Value {
        let dot = self.advance().unwrap();
        if let Some(property) = self
            .current()
            .filter(|t| matches!(t.kind, "keyword" | "identifier"))
        {
            self.advance();
            json!({"type":"property_access","object":object,"property":property.value,"line":dot.line,"column":dot.column})
        } else {
            self.error(message);
            object
        }
    }

    fn command_index(&mut self, object: Value) -> Value {
        let bracket = self.advance().unwrap();
        let index = self.parse_expression();
        self.expect("bracket_close");
        json!({"type":"indexed_access","object":object,"index":index,"line":bracket.line,"column":bracket.column})
    }

    fn command_indices(&mut self, mut target: Value) -> Value {
        let mut indices = 0;
        while self.at("bracket_open") {
            if indices == MAX_NESTING {
                return self.nesting_limit();
            }
            indices += 1;
            target = self.command_index(target);
        }
        target
    }

    fn command_assignment_op(&mut self) -> Option<&'a str> {
        if (self.at("operator") && self.value("=")) || self.at("compound_operator") {
            self.advance().map(|t| t.value)
        } else {
            None
        }
    }

    pub(super) fn parse_buffer_var(&mut self) -> Value {
        let token = self.advance().unwrap();
        let mut target = variable_target(token, "buffer_variable", token.value);
        if self.at("operator") && self.value(".") {
            target = self.command_property(target, "Expected property name after '.' in variable");
        }
        target = self.command_indices(target);
        let operator = self.command_assignment_op();
        if operator.is_none() {
            self.error("Expected assignment operator after global variable");
        }
        let value = self.parse_expression();
        json!({"type":"buffer_variable_assignment","target":target,"operator":operator,"value":value,
               "line":token.line,"column":token.column})
    }

    pub(super) fn parse_global_variable(&mut self) -> Value {
        let token = self.advance().unwrap();
        let mut name = token.value.to_string();
        while self.at("comment") || self.at("identifier") {
            name.push_str(self.advance().unwrap().value);
        }
        let mut target = variable_target(token, "global_variable", &name);
        let mut selectors = 0;
        while self.at("bracket_open") || self.value(".") {
            if selectors == MAX_NESTING {
                return self.nesting_limit();
            }
            selectors += 1;
            if self.at("bracket_open") {
                target = self.command_index(target);
            } else {
                let has_property = self
                    .peek(1)
                    .is_some_and(|t| matches!(t.kind, "identifier" | "keyword"));
                target = self.command_property(
                    target,
                    "Expected property name after '.' in global variable",
                );
                if !has_property {
                    break;
                }
            }
        }
        if self.value("->")
            || (self.at("paren_open")
                && self.current().unwrap().line == self.tokens[self.pos - 1].line)
        {
            let expression = self.parse_postfix_expression(target);
            return json!({"type":"expression_statement","expression":expression,"line":token.line,"column":token.column});
        }
        let operator = self.command_assignment_op();
        if operator.is_none() {
            let kind = self.current().map_or("end of input", |t| t.kind);
            self.error(format!(
                "Expected assignment operator after global variable: {kind}"
            ));
        }
        let value = self.parse_expression();
        json!({"type":"global_variable_assignment","target":target,"operator":operator,"value":value,
                "line":token.line,"column":token.column})
    }

    pub(super) fn parse_range_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        let command = self.parse_statement();
        json!({"type":"range_command","range":"%","command":command,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_runtime_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let bang = if token.kind == "runtime_command" {
            Some(true)
        } else if token.value == "runtime" {
            self.current()
                .map(|t| t.kind == "operator" && t.value == "!")
        } else {
            Some(false)
        };
        if token.kind != "runtime_command" && bang == Some(true) {
            self.advance();
        }
        let mut pattern = String::new();
        while let Some(t) = self
            .current()
            .filter(|t| t.kind != "keyword" && t.value != "\n")
        {
            pattern.push_str(t.value);
            self.advance();
        }
        json!({"type":"runtime_statement","bang":bang,"pattern":trim_command_argument(&pattern),"line":token.line,"column":token.column})
    }

    pub(super) fn parse_filter_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        self.expect("paren_open");
        let mut depth = 1;
        // The reference recognizes the nesting of the following token after consuming an argument.
        while self.current().is_some() && depth > 0 {
            self.advance();
            if self.at("paren_open") {
                depth += 1;
            }
            if self.at("paren_close") {
                depth -= 1;
            }
        }
        if depth == 0 {
            self.advance();
        } else {
            self.expect("paren_close");
        }
        json!({"type":"filter_command","line":token.line,"column":token.column})
    }

    pub(super) fn parse_augroup_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let name = if self.at("identifier") {
            self.advance().map(|t| t.value)
        } else {
            self.error("Expected augroup name");
            None
        };
        if name.is_some_and(|s| s.eq_ignore_ascii_case("END")) {
            return json!({"type":"augroup_end","line":token.line,"column":token.column});
        }
        let mut body = Vec::new();
        while let Some(t) = self.current() {
            if matches!(t.kind, "keyword" | "identifier")
                && t.value == "augroup"
                && self.peek(1).is_some_and(|n| {
                    matches!(n.kind, "keyword" | "identifier")
                        && n.value.eq_ignore_ascii_case("END")
                })
            {
                self.advance();
                self.advance();
                break;
            }
            let stmt = self.parse_statement();
            if !stmt.is_null() {
                body.push(stmt);
            }
        }
        json!({"type":"augroup_statement","name":name,"body":body,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_execute_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let expr = self.parse_expression();
        let expressions: Vec<_> = (!expr.is_null()).then_some(expr).into_iter().collect();
        json!({"type":"execute_statement","expressions":expressions,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_let_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let mut target = Value::Null;
        if let Some(t) = self.current() {
            if variable_kind(t.kind) {
                self.advance();
                target = variable_target(t, t.kind, t.value);
                if self.at("operator") && self.value(".") {
                    target = self.command_property(target, "Expected property name after '.'");
                }
                target = self.command_indices(target);
            } else if t.kind == "register_access" {
                self.advance();
                target = json!({"type":"register_access","register":t.value,"line":t.line,"column":t.column});
            } else if t.kind == "bracket_open" {
                self.advance();
                let mut targets = Vec::new();
                while let Some(v) = self.current().filter(|v| v.kind != "bracket_close") {
                    if v.kind == "comma" {
                        self.advance();
                    } else if variable_kind(v.kind)
                        && !matches!(v.kind, "buffer_local" | "window_local" | "tab_local")
                    {
                        targets.push(variable_target(v, v.kind, v.value));
                        self.advance();
                    } else {
                        self.error("Expected variable name in destructuring assignment");
                        while self
                            .current()
                            .is_some_and(|n| !matches!(n.kind, "comma" | "bracket_close"))
                        {
                            self.advance();
                        }
                    }
                }
                self.expect("bracket_close");
                target = json!({"type":"destructuring_assignment","targets":targets,"line":t.line,"column":t.column});
            } else {
                self.error("Expected variable name after let");
            }
        }
        let operator = self.command_assignment_op();
        if operator.is_none() {
            self.error("Expected assignment operator after variable in let statement");
        }
        let value = self.parse_expression();
        json!({"type":"let_statement","target":target,"operator":operator,"value":value,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_unlet_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        if self.value("!") {
            self.advance();
        }
        let mut target = Value::Null;
        if let Some(t) = self.current() {
            if variable_kind(t.kind) {
                self.advance();
                target = variable_target(t, t.kind, t.value);
                target = self.command_indices(target);
            } else {
                self.error("Expected variable name after 'unlet'");
            }
        }
        json!({"type":"unlet_statement","target":target,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_autocmd_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let event = if self.at("identifier") {
            self.advance().map(|t| t.value)
        } else if self.at("operator") && self.value("!") {
            self.advance();
            None
        } else {
            let kind = self.current().map_or("end of input", |t| t.kind);
            self.error(format!("Expected event name after 'autocmd' | {kind}"));
            None
        };
        let pattern = self.advance().map(|t| t.value);
        let mut parts = Vec::new();
        while self
            .current()
            .is_some_and(|t| t.kind != "comment" && t.value != "\n")
        {
            parts.push(token_node(self.advance()));
        }
        json!({"type":"autocmd_statement","event":event,"pattern":pattern,"command_parts":parts,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_echo_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let expression = self.parse_expression();
        json!({"type":"echo_statement","expression":expression,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_comment(&mut self) -> Value {
        let token = self.current().unwrap();
        let mut comment = token.value;
        if let Some((first, rest)) = comment.split_once('\n') {
            comment = first;
            let remainder = trim_command_argument(rest);
            if !remainder.is_empty() {
                self.tokens[self.pos] = Token {
                    kind: "string",
                    value: first,
                    arguments: None,
                    ..token
                };
                self.tokens.insert(
                    self.pos + 1,
                    Token {
                        kind: "comment",
                        value: remainder,
                        line: token.line + 1,
                        column: 0,
                        arguments: None,
                    },
                );
            }
        }
        self.advance();
        json!({"type":"comment","value":comment,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_command_definition(&mut self) -> Value {
        let token = self.advance().unwrap();
        let has_bang = self.at("operator") && self.value("!");
        if has_bang {
            self.advance();
        }
        let mut attributes = Vec::new();
        while let Some(t) = self.current().filter(|t| {
            (t.kind == "operator" && t.value == "-")
                || (t.kind == "identifier" && t.value.starts_with('-'))
        }) {
            self.advance();
            if t.kind == "identifier" {
                attributes.push(t.value.to_string());
            } else if self.at("identifier") {
                attributes.push(format!("-{}", self.advance().unwrap().value));
            }
            if self.at("operator") && self.value("=") {
                let mut attr = attributes.pop().unwrap_or_default();
                self.advance();
                if let Some(mut last) = self.current().filter(|v| v.line == token.line) {
                    self.advance();
                    attr.push('=');
                    attr.push_str(last.value);
                    while let Some(v) = self.current().filter(|v| {
                        v.line == token.line && v.column == last.column + last.value.chars().count()
                    }) {
                        attr.push_str(v.value);
                        self.advance();
                        last = v;
                    }
                    attributes.push(attr);
                }
            }
        }
        if self.current().is_some_and(continuation) {
            self.advance();
        }
        let name = if self.at("identifier") {
            self.advance().map(|t| t.value)
        } else {
            self.error("Expected command name");
            None
        };
        let mut implementation = Vec::new();
        let mut body_line = self.tokens[self.pos - 1].line;
        let block = self
            .current()
            .is_some_and(|t| t.kind == "brace_open" && t.line == body_line);
        let mut depth = 0;
        while let Some(t) = self.current() {
            if !block {
                if t.kind == "comment" {
                    break;
                }
                if t.line != body_line {
                    if !continuation(t) {
                        break;
                    }
                    body_line = t.line;
                }
            }
            implementation.push(token_node(self.advance()));
            if block {
                match t.kind {
                    "brace_open" => depth += 1,
                    "brace_close" => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
            }
        }
        if block && depth > 0 {
            self.error_at("Expected } after command body", Some(token));
        }
        json!({"type":"command_definition","name":name,"has_bang":has_bang,"attributes":attributes,"implementation":implementation,
            "line":token.line,"column":token.column})
    }

    pub(super) fn parse_silent_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        let bang = self.at("operator") && self.value("!");
        if bang {
            self.advance();
        }
        let command = if self.at("operator") && self.value("%") {
            let range = self.advance().unwrap();
            if let Some(cmd) = self
                .current()
                .filter(|t| matches!(t.kind, "keyword" | "identifier"))
            {
                self.advance();
                let mut args = Vec::new();
                while self.current().is_some_and(|t| t.kind != "comment") {
                    args.push(token_node(self.advance()));
                }
                json!({"type":"range_command","range":"%","command":{"type":"command","name":cmd.value,"args":args,
                    "line":cmd.line,"column":cmd.column},"line":range.line,"column":range.column})
            } else {
                let location = self.current().unwrap_or(Token {
                    column: range.column + 1,
                    ..range
                });
                self.error_at("Expected command after range operator '%'", Some(location));
                Value::Null
            }
        } else {
            self.parse_statement()
        };
        json!({"type":"silent_command","has_bang":bang,"command":command,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_delete_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        let register = if self
            .current()
            .is_some_and(|t| matches!(t.kind, "identifier" | "operator") && t.value == "_")
        {
            self.advance().map(|t| t.value)
        } else {
            None
        };
        json!({"type":"delete_command","register":register,"line":token.line,"column":token.column})
    }

    fn parse_brace_sequence_value(&mut self) -> Value {
        let mut value = String::new();
        while let Some(t) = self
            .current()
            .filter(|t| matches!(t.kind, "brace_open" | "brace_close" | "comma"))
        {
            value.push_str(t.value);
            self.advance();
        }
        let next = self.current();
        json!({"type":"brace_sequence","value":value,"line":next.map_or(0,|t|t.line),"column":next.map_or(0,|t|t.column)})
    }

    fn parse_comma_separated_value(&mut self) -> Value {
        if !self.at("identifier") {
            return self.parse_expression();
        }
        let mut values = vec![self.advance().unwrap().value];
        while self.at("comma") {
            self.advance();
            if !self.at("identifier") {
                break;
            }
            values.push(self.advance().unwrap().value);
        }
        let next = self.current();
        json!({"type":"comma_separated_value","values":values,"line":next.map_or(0,|t|t.line),"column":next.map_or(0,|t|t.column)})
    }

    pub(super) fn parse_set_command(&mut self) -> Value {
        let cmd = self.current().unwrap();
        if self
            .peek(1)
            .is_some_and(|t| continuation(t) && t.line != cmd.line)
        {
            return self.parse_command_line_call();
        }
        self.advance();
        let mut first = self.parse_set_option(cmd);
        let mut rest = Vec::new();
        while let Some(t) = self
            .current()
            .filter(|t| t.line == cmd.line && matches!(t.kind, "identifier" | "type"))
        {
            rest.push(self.parse_set_option(t));
        }
        if !rest.is_empty() {
            rest.insert(0, first.clone());
            first["options"] = Value::Array(rest);
        }
        first
    }

    fn parse_set_option(&mut self, location: Token<'a>) -> Value {
        let line = location.line;
        let column = location.column;
        let option = match self.current() {
            Some(t) if matches!(t.kind, "identifier" | "type" | "option_variable") => {
                self.advance();
                t.value.strip_prefix('&').unwrap_or(t.value)
            }
            _ => {
                self.error_at(
                    "Expected option name after 'set'",
                    self.current().or(Some(Token {
                        column: column + 3,
                        ..location
                    })),
                );
                return json!({"type":"set_command","option":null,"value":null,"reset_to_vim_default":false,"line":line,"column":column});
            }
        };
        let reset = self
            .current()
            .is_some_and(|t| t.kind == "option_variable" && matches!(t.value, "&vim" | "&"));
        if reset {
            self.advance();
        }
        let mut value = Value::Null;
        if self.at("operator") && self.value("=") {
            self.advance();
            value = match self.current() {
                None => json!(""),
                Some(t) if t.line != line || t.value == "|" => json!(""),
                Some(t) if t.kind == "keyword" => {
                    self.advance();
                    json!(t.value)
                }
                Some(t) if option == "foldmarker" && t.kind == "brace_open" => {
                    self.parse_brace_sequence_value()
                }
                _ if matches!(
                    option,
                    "completeopt" | "formatoptions" | "guioptions" | "wildoptions"
                ) =>
                {
                    self.parse_comma_separated_value()
                }
                _ => self.parse_expression(),
            };
        } else if self.at("operator") && (self.value("-") || self.value("+")) {
            let first = self.advance().unwrap().value;
            let mut operator = first.to_string();
            if self.current().is_some_and(|t| {
                t.kind == "operator"
                    && (t.value == "=" || (first == "-" && matches!(t.value, "+" | "^")))
            }) {
                operator.push_str(self.advance().unwrap().value);
            }
            value = json!({"type":"option_operation","operator":operator,"value":self.parse_expression(),"line":line,"column":column});
        }
        json!({"type":"set_command","option":option,"value":value,"reset_to_vim_default":reset,"line":line,"column":column})
    }

    fn take_command_argument(&mut self, line: usize, kind: &str) -> Option<&'a str> {
        if self
            .current()
            .is_some_and(|t| t.line == line && t.kind == kind)
        {
            self.advance().map(|t| t.value)
        } else {
            None
        }
    }

    pub(super) fn parse_syntax_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        let subcommand = self.take_command_argument(token.line, "identifier");
        let group = self.take_command_argument(token.line, "identifier");
        let pattern = self.take_command_argument(token.line, "regex");
        let mut args = Vec::new();
        let mut argument_line = token.line;
        while let Some(t) = self
            .current()
            .filter(|t| t.kind != "comment" && t.value != "|")
        {
            if t.line != argument_line {
                if !continuation(t) {
                    break;
                }
                argument_line = t.line;
            }
            args.push(t.value);
            self.advance();
        }
        json!({"type":"syntax_command","subcommand":subcommand,"group_name":group,"pattern":pattern,
               "args":trim_command_argument(&args.join(" ")),"line":token.line,"column":token.column})
    }

    pub(super) fn parse_highlight_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        if self
            .current()
            .is_some_and(|t| t.line == token.line && matches!(t.value, "def" | "default"))
        {
            self.advance();
        }
        if self
            .current()
            .is_some_and(|t| t.line == token.line && t.value == "link")
        {
            self.advance();
        }
        let group = self.take_command_argument(token.line, "identifier");
        let mut attributes = serde_json::Map::new();
        while let Some(t) = self
            .current()
            .filter(|t| t.line == token.line && t.kind != "comment" && t.value != "|")
        {
            self.advance();
            if t.kind == "identifier" && self.at("operator") && self.value("=") {
                self.advance();
                if let Some(v) = self
                    .current()
                    .filter(|v| matches!(v.kind, "identifier" | "number" | "hex_color"))
                {
                    attributes.insert(t.value.to_string(), json!(v.value));
                    self.advance();
                }
            }
        }
        json!({"type":"highlight_command","group_name":group,"attributes":attributes,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_sleep_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        let duration = if self.at("number") {
            self.advance().map(|t| t.value)
        } else {
            self.error_at(
                "Expected duration after 'sleep'",
                self.current().or(Some(Token {
                    column: token.column + 5,
                    ..token
                })),
            );
            None
        };
        json!({"type":"sleep_command","duration":duration,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_source_command(&mut self) -> Value {
        let token = self.advance().unwrap();
        let mut path = String::new();
        while let Some(t) = self.current().filter(|t| t.kind != "comment") {
            path.push_str(t.value);
            self.advance();
        }
        json!({"type":"source_command","file_path":path,"line":token.line,"column":token.column})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_nested_selectors_in_assignment_commands() {
        for source in [
            format!("g:obj{} = 1", ".key".repeat(300)),
            format!("let s:dict{} = 1", "[0]".repeat(300)),
            format!("unlet s:dict{}", "[0]".repeat(300)),
        ] {
            let parsed = crate::parse(&source);
            assert_eq!(
                parsed["errors"][0]["message"],
                "Parser nesting limit exceeded"
            );
        }
    }

    #[test]
    fn command_body_keeps_raw_tokens_and_resumes_at_the_next_statement() {
        let source = "vim9script\ncommand! -nargs=? -complete=customlist,Complete Now {\n echo 'body'\n}\nvar after = 1";
        let parsed = crate::parse(source);
        let command = &parsed["ast"]["body"][1];
        assert_eq!(parsed["errors"], json!([]));
        assert_eq!(command["name"], "Now");
        assert_eq!(command["has_bang"], true);
        assert_eq!(
            command["attributes"],
            json!(["-nargs=?", "-complete=customlist,Complete"])
        );
        assert_eq!(
            command["implementation"],
            json!([
                {"type": "brace_open", "value": "{", "line": 2, "column": 53},
                {"type": "identifier", "value": "echo", "line": 3, "column": 2},
                {"type": "string", "value": "'body'", "line": 3, "column": 7},
                {"type": "brace_close", "value": "}", "line": 4, "column": 1}
            ])
        );
        assert_eq!(parsed["ast"]["body"][2]["name"], "after");
    }

    #[test]
    fn option_values_stop_at_command_boundaries() {
        let source = "set foldmarker={{{,}}} | setlocal t_ve=\nset completeopt=menu,menuone | set ts&vim\nreturn 1";
        let parsed = crate::parse(source);
        let nodes = parsed["ast"]["body"].as_array().unwrap();
        assert_eq!(parsed["errors"], json!([]));
        assert_eq!(nodes.len(), 5);
        assert_eq!(nodes[0]["value"]["value"], "{{{,}}}");
        assert_eq!(nodes[1]["value"], "");
        assert_eq!(nodes[2]["value"]["values"], json!(["menu", "menuone"]));
        assert_eq!(nodes[3]["reset_to_vim_default"], true);
        assert_eq!(nodes[4]["type"], "return_statement");
    }

    #[test]
    fn command_errors_report_the_original_source_locations_at_eof() {
        for (source, message, position, column) in [
            (
                "command! Foo {\necho 1",
                "Expected } after command body",
                6,
                1,
            ),
            (
                "silent %",
                "Expected command after range operator '%'",
                2,
                9,
            ),
            ("set", "Expected option name after 'set'", 1, 4),
            ("sleep", "Expected duration after 'sleep'", 1, 6),
        ] {
            let parsed = crate::parse(source);
            assert_eq!(
                parsed["errors"],
                json!([
                    { "message": message, "position": position, "line": 1, "column": column }
                ]),
                "{source}"
            );
        }
    }
}
