use super::*;

fn terminal_mapping(token: Token<'_>) -> Value {
    let mut arguments = token
        .arguments
        .unwrap_or("")
        .trim_start_matches(|ch: char| ch.is_ascii_whitespace());
    let mut options = Vec::new();
    while let Some((option, rest)) = arguments.split_once('>') {
        if !matches!(
            option.to_ascii_lowercase().as_str(),
            "<buffer" | "<nowait" | "<silent" | "<script" | "<expr" | "<unique" | "<special"
        ) {
            break;
        }
        options.push(&arguments[..option.len() + 1]);
        arguments = rest.trim_start_matches([' ', '\t']);
    }
    let (key, target) = arguments
        .split_once([' ', '\t'])
        .map_or((arguments, ""), |(key, body)| {
            (key, body.trim_start_matches([' ', '\t']))
        });
    json!({"type":"mapping_statement", "command":token.value, "options":options, "key_sequence":(!key.is_empty()).then_some(key), "target":target, "line":token.line, "column":token.column})
}

fn delimiter_depth(token: Token<'_>) -> isize {
    match token.kind {
        "paren_open" | "bracket_open" | "brace_open" => 1,
        "builtin_funcs" if token.value.ends_with('(') => 1,
        "paren_close" | "bracket_close" | "brace_close" => -1,
        _ => 0,
    }
}

fn continuation(operator: &str) -> bool {
    matches!(
        operator,
        "." | ".."
            | "+"
            | "-"
            | "*"
            | "/"
            | "="
            | "=="
            | "==#"
            | "==?"
            | "!="
            | ">"
            | "<"
            | ">="
            | "<="
            | "&&"
            | "||"
            | "??"
            | "?"
            | ":"
            | "->"
            | "=>"
    )
}

impl<'a> Parser<'a> {
    pub(super) fn parse_statement(&mut self) -> Value {
        self.nest(Self::statement)
    }

    fn statement(&mut self) -> Value {
        while self.at("operator") && self.value("|") {
            self.advance();
        }
        let Some(token) = self.current() else {
            return Value::Null;
        };
        let next = self.peek(1);
        let next_kind = next.map(|t| t.kind);
        match token.kind {
            "keyword" => match token.value {
                "endif" | "endwhile" | "endfor" | "endfunction" | "endfunc" | "enddef" => {
                    self.advance();
                    json!({"type":format!("{}_marker", token.value),"line":token.line,"column":token.column})
                }
                "continue" | "break" => {
                    self.advance();
                    json!({"type":format!("{}_statement",token.value),"line":token.line,"column":token.column})
                }
                "catch" | "finally" | "endtry" => {
                    self.advance();
                    Value::Null
                }
                "try" => self.parse_try_statement(),
                "throw" => self.parse_throw_statement(),
                "nnoremap" | "nmap" | "inoremap" | "imap" | "vnoremap" | "vmap" | "xnoremap"
                | "xmap" | "cnoremap" | "cmap" | "noremap" | "map" => {
                    self.parse_mapping_statement()
                }
                "runtime" => self.parse_runtime_statement(),
                "if" => self.parse_if_statement(),
                "command" if next.is_some_and(|t| t.value == "->") => {
                    self.parse_expression_statement()
                }
                "command" => self.parse_command_definition(),
                "while" => self.parse_while_statement(),
                "for" => self.parse_for_statement(),
                "def" => self.parse_def_function(),
                "function"
                    if next.is_some_and(|t| {
                        matches!(t.kind, "identifier" | "script_local")
                            || (t.kind == "operator" && t.value == "!")
                    }) =>
                {
                    self.parse_legacy_function()
                }
                "function" => self.parse_expression_statement(),
                "return" => self.parse_return_statement(),
                "var" | "const" | "final" => self.parse_variable_declaration(),
                "import" => self.parse_import_statement(),
                "export" => self.parse_export_statement(),
                "vim9script" => {
                    self.advance();
                    json!({"type":"vim9script_declaration","line":token.line,"column":token.column})
                }
                "scriptencoding" => self.parse_scriptencoding(),
                "autocmd" => self.parse_autocmd_statement(),
                "execute" | "exec" => self.parse_execute_statement(),
                "let" => self.parse_let_statement(),
                "unlet" => self.parse_unlet_statement(),
                "echohl" | "echomsg" | "echoerr" | "echom" => self.parse_echo_statement(),
                "augroup" => self.parse_augroup_statement(),
                "silent" => self.parse_silent_command(),
                "call" => self.parse_call_statement(),
                "delete" if next_kind == Some("paren_open") => {
                    self.advance();
                    self.parse_function_call(token.value, token.line, token.column)
                }
                "delete" => self.parse_delete_command(),
                "set" | "setlocal" => self.parse_set_command(),
                "syntax" => self.parse_syntax_command(),
                "highlight" | "hi" => self.parse_highlight_command(),
                "sleep" => self.parse_sleep_command(),
                "source" => self.parse_source_command(),
                "elseif" | "else" => token_node(self.advance()),
                "class" => self.parse_named_definition("class_definition", "endclass"),
                _ => {
                    self.unexpected_statement(token, format!("Unexpected keyword: {}", token.value))
                }
            },
            "terminal_mapping" => {
                self.advance();
                terminal_mapping(token)
            }
            "runtime_command" => self.parse_runtime_statement(),
            "identifier" => match token.value {
                "type" if next_kind == Some("identifier") => self.parse_type_alias(),
                "lcd" | "chdir" | "cd" | "tcd" | "setl" | "redraw" | "quit" | "cunmap"
                | "abclear" | "wincmd"
                    if next_kind != Some("paren_open") =>
                {
                    self.parse_command_line_call()
                }
                "func"
                    if matches!(
                        next_kind,
                        Some("identifier" | "global_variable" | "script_local" | "operator")
                    ) =>
                {
                    self.parse_legacy_function()
                }
                "syn" if next_kind == Some("identifier") => self.parse_syntax_command(),
                "hi" | "highlight" => self.parse_highlight_command(),
                "echo" => self.parse_echo_statement(),
                "augroup" => self.parse_augroup_statement(),
                "au" | "autocmd" => self.parse_autocmd_statement(),
                "filter" | "filt" => self.parse_filter_command(),
                _ => self.parse_expression_statement(),
            },
            "comment" => self.parse_comment(),
            "string" if token.value.starts_with('"') => self.parse_comment(),
            "string" => self.parse_string(),
            "silent_bang" => self.parse_silent_command(),
            "percentage" => self.parse_range_command(),
            "global_variable" => self.parse_global_variable(),
            "buffer_local" => self.parse_buffer_var(),
            "vimfuncs" => {
                self.advance();
                self.current().map_or(Value::Null, |t| {
                    self.parse_function_call(t.value, t.line, t.column)
                })
            }
            "builtin_funcs" => self.parse_builtin_function_call(),
            "compound_operator" => {
                self.advance();
                self.parse_expression()
            }
            "colon" => self.parse_command_line_call(),
            "paren_open" | "bracket_open" => self.parse_expression_statement(),
            // The reference treats an opaque heredoc as the remainder of this parser's input.
            "heredoc" => {
                self.pos = self.tokens.len();
                Value::Null
            }
            "ex_command_line"
            | "comma"
            | "number"
            | "paren_close"
            | "brace_close"
            | "interpolated_string"
            | "bracket_close"
            | "operator"
            | "question_mark"
            | "mode_command"
            | "exec_command" => token_node(self.advance()),
            _ => self.unexpected_statement(token, format!("Unexpected token type: {}", token.kind)),
        }
    }

    fn unexpected_statement(&mut self, token: Token<'a>, message: String) -> Value {
        self.warnings.push(
            json!({"message":message,"position":self.pos,"line":token.line,"column":token.column}),
        );
        self.advance();
        Value::Null
    }

    fn parse_if_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let condition = self.parse_expression();
        let mut then_branch = Vec::new();
        let mut else_branch = Vec::new();
        let one_line = self.at("operator") && self.value("|");
        if one_line {
            self.advance();
            let stmt = self.parse_statement();
            if !stmt.is_null() {
                then_branch.push(stmt);
            }
            if self.at("operator") && self.value("|") {
                self.advance();
                if !self.expect_keyword("endif") {
                    self.error("Expected 'endif' after '|' in one-line if statement");
                }
            }
        } else {
            then_branch = self.parse_body_until(&["else", "elseif", "endif"]);
            if self.at("keyword") && self.value("else") {
                self.advance();
                else_branch = self.parse_body_until(&["endif"]);
            } else if self.at("keyword") && self.value("elseif") {
                else_branch.push(self.nest(Self::parse_if_statement));
                return json!({"type":"if_statement","condition":condition,"then_branch":then_branch,"else_branch":else_branch,"line":token.line,"column":token.column});
            }
            self.expect_end_keyword(&["endif"]);
        }
        json!({"type":"if_statement","condition":condition,"then_branch":then_branch,"else_branch":else_branch,"one_line":one_line,"line":token.line,"column":token.column})
    }

    fn parse_while_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let condition = self.parse_expression();
        let body = self.parse_body_until(&["endwhile"]);
        self.expect_end_keyword(&["endwhile"]);
        json!({"type":"while_statement","condition":condition,"body":body,"line":token.line,"column":token.column})
    }

    fn parse_for_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let (field, variables) = if self.at("bracket_open") || self.at("paren_open") {
            let close = if self.at("bracket_open") {
                "bracket_close"
            } else {
                "paren_close"
            };
            self.advance();
            let vars = self.parse_loop_variables();
            self.expect(close);
            ("loop_vars", json!(vars))
        } else {
            let mut var = Value::Null;
            if self.current().is_some_and(|t| {
                matches!(
                    t.kind,
                    "identifier"
                        | "local_variable"
                        | "global_variable"
                        | "script_local"
                        | "builtin_funcs"
                )
            }) {
                var = token_node(self.advance());
                if self.at("colon") {
                    self.advance();
                    var["var_type"] = self.parse_type();
                }
            } else {
                self.error("Expected identifier as for loop variable");
            }
            ("loop_var", var)
        };
        self.expect_in_keyword();
        let iterable = self.parse_expression();
        let body = self.parse_body_until(&["endfor"]);
        self.expect_end_keyword(&["endfor"]);
        let mut result = json!({"type":"for_statement","iterable":iterable,"body":body,"line":token.line,"column":token.column});
        result[field] = variables;
        result
    }

    fn parse_def_function(&mut self) -> Value {
        let token = self.advance().unwrap();
        if self.value("!") {
            self.advance();
        }
        let name = self
            .current()
            .filter(|t| matches!(t.kind, "identifier" | "global_variable" | "type"));
        if name.is_some() {
            self.advance();
        }
        self.expect("paren_open");
        let params = self.parse_parameter_list();
        let return_type =
            if self.at("colon") && self.current().is_some_and(|t| t.line == token.line) {
                self.advance();
                self.parse_type()
            } else {
                Value::Null
            };

        // Confine recovery to the function body so that a malformed statement
        // cannot swallow its closing keyword or the next top-level declaration.
        let start = self.pos;
        let mut depth: usize = 1;
        while let Some(t) = self.current() {
            if t.kind == "keyword" {
                if t.value == "enddef" {
                    if depth == 1 {
                        break;
                    }
                    depth -= 1;
                } else if t.value == "def" {
                    let highlight_modifier = self
                        .pos
                        .checked_sub(1)
                        .and_then(|p| self.tokens.get(p))
                        .is_some_and(|p| p.line == t.line && matches!(p.value, "hi" | "highlight"));
                    if !highlight_modifier {
                        depth += 1;
                    }
                }
            }
            self.advance();
        }
        let mut nested = Parser::new(self.tokens[start..self.pos].to_vec(), self.source);
        nested.depth = self.depth;
        let mut program = nested.parse_program();
        for issue in nested.errors.iter_mut().chain(nested.warnings.iter_mut()) {
            if let Some(p) = issue["position"].as_u64() {
                issue["position"] = json!(start + p as usize);
            }
        }
        self.errors.extend(nested.errors);
        self.warnings.extend(nested.warnings);
        if self.current().is_some() {
            self.advance();
        } else {
            self.error_at("Expected enddef to close block", Some(token));
        }
        json!({"type":"def_function","name":name.map(|t|t.value),"params":params,"return_type":return_type,"body":program["body"].take(),"line":token.line,"column":token.column})
    }

    fn parse_parameter_list(&mut self) -> Vec<Value> {
        let mut params = Vec::new();
        while self.current().is_some() && !self.at("paren_close") {
            let name = self.advance().unwrap();
            let annotation = if self.at("colon") {
                self.advance();
                self.parse_type()
            } else {
                Value::Null
            };
            params.push(json!({"type":"parameter","name":name.value,"param_type":annotation,"line":name.line,"column":name.column}));
            let mut depth = 0;
            while let Some(t) = self.current() {
                if depth == 0 && matches!(t.kind, "comma" | "paren_close") {
                    break;
                }
                depth += delimiter_depth(t);
                self.advance();
            }
            if self.at("comma") {
                self.advance();
            }
        }
        self.expect("paren_close");
        params
    }

    fn parse_type_alias(&mut self) -> Value {
        let token = self.advance().unwrap();
        let name = self.expect("identifier");
        let value = if self.value("=") {
            self.advance();
            self.parse_type()
        } else {
            self.error_at("Expected = after type alias name", Some(token));
            Value::Null
        };
        json!({"type":"type_alias","name":name.map(|t|t.value),"value":value,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_type(&mut self) -> Value {
        self.nest(Self::type_annotation)
    }

    fn type_annotation(&mut self) -> Value {
        if self.at("ellipsis") {
            self.advance();
            return json!({"type":"variadic_type","element_type":self.parse_type()});
        }
        let Some(name) = self
            .current()
            .filter(|t| matches!(t.kind, "identifier" | "keyword" | "type"))
        else {
            self.error("Expected type identifier");
            self.advance();
            return json!("unknown");
        };
        self.advance();
        if self.value(".") && self.peek(1).is_some_and(|t| t.kind == "identifier") {
            self.advance();
            return json!(format!("{}.{}", name.value, self.advance().unwrap().value));
        }
        if self.at("operator") && self.value("<") {
            self.advance();
            let mut inner = self.parse_type();
            if name.value == "tuple" {
                let mut types = vec![inner];
                while self.at("comma") {
                    self.advance();
                    types.push(self.parse_type());
                }
                inner = Value::Array(types);
            }
            if self.value(">") {
                self.advance();
            } else {
                self.error("Expected > after generic type");
            }
            return json!({"type":"generic_type","base_type":name.value,"inner_type":inner,"line":name.line,"column":name.column});
        }
        if name.value == "func" && self.at("paren_open") {
            self.advance();
            let mut parameters = Vec::new();
            while self.current().is_some() && !self.at("paren_close") {
                parameters.push(self.parse_type());
                if !self.at("comma") {
                    break;
                }
                self.advance();
            }
            self.expect("paren_close");
            let result = if self.at("colon") {
                self.advance();
                self.parse_type()
            } else {
                Value::Null
            };
            return json!({"type":"function_type","parameters":parameters,"return_type":result});
        }
        json!(name.value)
    }

    fn parse_variable_declaration(&mut self) -> Value {
        let token = self.advance().unwrap();
        let name = if self.at("bracket_open") {
            self.advance();
            let mut name = String::from("[");
            while let Some(t) = self.current() {
                name.push_str(t.value);
                if t.kind == "bracket_close" {
                    break;
                }
                self.advance();
            }
            name
        } else if self.at("identifier") {
            self.advance().unwrap().value.to_owned()
        } else {
            let kind = self.current().map_or("end of input", |t| t.kind);
            self.error(format!("Expected variable name: {kind}"));
            return Value::Null;
        };
        let annotation = if self.at("colon") {
            self.advance();
            self.parse_type()
        } else {
            Value::Null
        };
        let mut initializer = Value::Null;
        if self.at("operator") && self.value("=") {
            self.advance();
            let start = self.pos;
            let mut depth = 0;
            while let Some(t) = self.advance() {
                depth += delimiter_depth(t);
                let Some(next) = self.current() else {
                    break;
                };
                if next.line != t.line
                    && depth <= 0
                    && !continuation(next.value)
                    && !continuation(t.value)
                {
                    break;
                }
            }
            let expr = &self.tokens[start..self.pos];
            if expr.first().is_some_and(|t| {
                matches!(t.kind, "number" | "string" | "bracket_open" | "paren_open")
            }) {
                let mut nested = Parser::new(expr.to_vec(), "");
                nested.depth = self.depth;
                initializer = nested.parse_expression();
                self.errors.extend(nested.errors);
            }
        }
        json!({"type":"variable_declaration","var_type":token.value,"name":name,"var_type_annotation":annotation,"initializer":initializer,"line":token.line,"column":token.column})
    }

    fn parse_return_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let value = if self.current().is_some_and(|t| {
            t.line == token.line
                && t.value != "|"
                && t.kind != "semicolon"
                && !(t.kind == "keyword"
                    && matches!(
                        t.value,
                        "endif" | "endwhile" | "endfor" | "endfunction" | "endfunc"
                    ))
        }) {
            self.parse_expression()
        } else {
            Value::Null
        };
        json!({"type":"return_statement","value":value,"line":token.line,"column":token.column})
    }

    pub(super) fn parse_expression_statement(&mut self) -> Value {
        if self.at("identifier") && self.peek(1).is_some_and(|t| t.kind == "compound_operator") {
            let var = self.advance().unwrap();
            let op = self.advance().unwrap();
            let target =
                json!({"type":"identifier","name":var.value,"line":var.line,"column":var.column});
            return json!({"type":"compound_assignment","operator":op.value,"target":target,"value":self.parse_expression(),"line":op.line,"column":op.column});
        }
        let expr = self.parse_expression();
        let (line, column) = if expr.is_null() {
            (json!(0), json!(0))
        } else {
            (expr["line"].clone(), expr["column"].clone())
        };
        json!({"type":"expression_statement","expression":expr,"line":line,"column":column})
    }

    fn parse_import_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let autoload = self.value("autoload");
        let mut module = if autoload {
            self.advance().map(|t| t.value.to_owned())
        } else {
            None
        };
        let path = if self
            .current()
            .is_none_or(|t| t.line != token.line || t.kind == "comment" || t.value == "as")
        {
            self.error_at("Expected import path expression", Some(token));
            Value::Null
        } else {
            let mut expr = self.parse_expression();
            if expr["token_type"] == "string" {
                let value = expr["value"].take();
                if module.is_none() {
                    let quoted = value.as_str().unwrap_or("");
                    let path = quoted.get(1..quoted.len().saturating_sub(1)).unwrap_or("");
                    module = std::path::Path::new(path)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .and_then(|s| s.split('.').next())
                        .map(str::to_owned);
                }
                value
            } else {
                expr
            }
        };
        let mut alias = None;
        if self.value("as") {
            self.advance();
            if self.at("identifier") || self.at("keyword") {
                alias = self.advance().map(|t| t.value);
            } else {
                self.error("Expected identifier after 'as'");
            }
        }
        json!({"type":"import_statement","module":module,"path":path,"is_autoload":autoload,"as_name":alias,"line":token.line,"column":token.column})
    }

    fn parse_scriptencoding(&mut self) -> Value {
        self.advance();
        self.advance();
        json!({"type":"scriptencoding","encoding":self.current().map(|t|t.value)})
    }

    fn parse_export_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let Some(next) = self.current() else {
            self.error_at("Expected declaration after export", Some(token));
            return Value::Null;
        };
        if !matches!(next.kind, "identifier" | "keyword") {
            self.error("Expected declaration after export");
            self.advance();
            return Value::Null;
        }
        let item = match next.value {
            "type" => self.parse_type_alias(),
            "def" => self.parse_def_function(),
            "function" => self.parse_legacy_function(),
            "var" | "const" | "final" => self.parse_variable_declaration(),
            "class" => self.parse_named_definition("class_definition", "endclass"),
            "interface" => self.parse_named_definition("interface_definition", "endinterface"),
            "enum" => self.parse_named_definition("enum_definition", "endenum"),
            "abstract" => {
                self.advance();
                Value::Null
            }
            _ => {
                self.error(format!("Unexpected keyword after export: {}", next.value));
                self.advance();
                return Value::Null;
            }
        };
        json!({"type":"export_statement","export":item,"line":token.line,"column":token.column})
    }

    fn parse_named_definition(&mut self, kind: &str, end: &str) -> Value {
        while self.current().is_some() && !self.value(end) {
            self.advance();
        }
        json!({"type":kind})
    }

    fn parse_legacy_function(&mut self) -> Value {
        let token = self.advance().unwrap();
        let bang = self.at("operator") && self.value("!");
        if bang {
            self.advance();
        }
        let scoped = self.at("global_variable") || self.at("script_local");
        let name = if scoped {
            self.advance()
        } else {
            self.expect("identifier")
        };
        self.expect("paren_open");
        let params = self.parse_parameter_list_legacy();
        self.expect("paren_close");
        let mut attributes = Vec::new();
        while let Some(t) = self.current() {
            if (t.kind == "keyword" && t.value == "abort")
                || (matches!(t.kind, "identifier" | "type")
                    && matches!(t.value, "range" | "dict" | "closure"))
            {
                attributes.push(t.value);
                self.advance();
            } else {
                break;
            }
        }
        let endings = ["endfunction", "endfunc"];
        let body = self.parse_body_until(&endings);
        self.expect_end_keyword(&endings);
        let scope = name.filter(|_| scoped).and_then(|t| t.value.get(..2));
        json!({"type":"legacy_function","name":name.map(|t|t.value),"is_script_local":name.is_some_and(|t|t.kind=="script_local"),"scope":scope,"params":params,"has_bang":bang,"attributes":attributes,"body":body,"line":token.line,"column":token.column})
    }

    fn at_legacy_varargs(&self) -> bool {
        self.at("ellipsis") || self.at("operator") && self.value(".")
    }

    fn legacy_varargs(&mut self) -> Option<Value> {
        let first = self.current()?;
        if self.at("ellipsis") {
            self.advance();
        } else {
            let mut count = 0;
            while self.at("operator") && self.value(".") {
                self.advance();
                count += 1;
            }
            if count != 3 {
                return None;
            }
        }
        Some(json!({"type":"var_args_legacy","name":"...","line":first.line,"column":first.column}))
    }

    fn parse_parameter_list_legacy(&mut self) -> Vec<Value> {
        let mut params = Vec::new();
        if self.at("paren_close") {
            return params;
        }
        if self.at_legacy_varargs() {
            if let Some(arg) = self.legacy_varargs() {
                return vec![arg];
            }
        }
        loop {
            if self
                .current()
                .is_some_and(|t| matches!(t.kind, "identifier" | "type" | "arg_variable"))
            {
                let name = self.advance().unwrap();
                let prefixed = name.kind == "arg_variable";
                let default = if self.at("operator") && self.value("=") {
                    self.advance();
                    self.parse_expression()
                } else {
                    Value::Null
                };
                let mut param = json!({"type":"parameter","name":if prefixed {name.value.trim_start_matches("a:")} else {name.value},"default_value":default,"optional":!default.is_null(),"line":name.line,"column":name.column});
                if prefixed {
                    param["is_arg_prefixed"] = json!(true);
                }
                params.push(param);
            } else if self.at_legacy_varargs() {
                if let Some(arg) = self.legacy_varargs() {
                    params.push(arg);
                }
                break;
            } else {
                self.error("Expected parameter name");
                break;
            }
            if !self.at("comma") {
                break;
            }
            self.advance();
        }
        params
    }

    fn parse_try_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        let endings = ["catch", "finally", "endtry"];
        let body = self.parse_body_until(&endings);
        let mut catches = Vec::new();
        while self.at("keyword") && self.value("catch") {
            let catch = self.advance().unwrap();
            let mut pattern = String::new();
            while let Some(t) = self
                .current()
                .filter(|t| t.line == catch.line && t.kind != "comment" && t.value != "|")
            {
                pattern.push_str(t.value);
                self.advance();
            }
            let catch_body = self.parse_body_until(&endings);
            catches.push(json!({"type":"catch_clause","pattern":pattern.trim(),"body":catch_body,"line":catch.line,"column":catch.column}));
        }
        let finally = if self.at("keyword") && self.value("finally") {
            let t = self.advance().unwrap();
            json!({"type":"finally_clause","body":self.parse_body_until(&["endtry"]),"line":t.line,"column":t.column})
        } else {
            Value::Null
        };
        self.expect_end_keyword(&["endtry"]);
        json!({"type":"try_statement","body":body,"catch_clauses":catches,"finally_clause":finally,"line":token.line,"column":token.column})
    }

    fn parse_throw_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        json!({"type":"throw_statement","expression":self.parse_expression(),"line":token.line,"column":token.column})
    }

    fn parse_call_statement(&mut self) -> Value {
        let token = self.advance().unwrap();
        if self
            .current()
            .is_some_and(|t| t.kind == "paren_open" && t.column == token.column + token.value.len())
        {
            return self.parse_function_call("call", token.line, token.column);
        }
        let expr = if self.at("script_local") {
            let func = self.advance().unwrap();
            let mut args = Vec::new();
            if self.at("paren_open") {
                self.advance();
                if !self.at("paren_close") {
                    loop {
                        let arg = self.parse_expression();
                        if !arg.is_null() {
                            args.push(arg);
                        }
                        if !self.at("comma") {
                            break;
                        }
                        self.advance();
                    }
                }
                self.expect("paren_close");
            }
            json!({"type":"script_local_call","name":func.value,"arguments":args,"line":func.line,"column":func.column})
        } else {
            self.parse_expression()
        };
        json!({"type":"call_statement","expression":expr,"line":token.line,"column":token.column})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_statements_and_types_stop_with_one_located_error() {
        for source in [
            format!("{}{}", "if 1\n".repeat(200), "endif\n".repeat(200)),
            format!("if 1\n{}endif\n", "elseif 1\n".repeat(200)),
            format!("{}{}", "def F()\n".repeat(200), "enddef\n".repeat(200)),
            format!("var x: {}number{}", "list<".repeat(200), ">".repeat(200)),
        ] {
            let result = crate::parse(&source);
            let errors = result["errors"].as_array().unwrap();
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0]["message"], "Parser nesting limit exceeded");
            assert!(errors[0]["line"].as_u64().unwrap() > 0);
        }
    }

    #[test]
    fn recovery_in_nested_definitions_preserves_token_positions_and_following_declarations() {
        let source = "vim9script\nexport def Outer(x: tuple<number, string>)\n  def Inner()\n    var 23\n  enddef\nenddef\nvar tail = 4\n";
        let mut parser = Parser::new(crate::tokenize(source), source);
        let tree = parser.parse_program();
        assert_eq!(
            tree["body"][1]["export"]["params"][0]["param_type"]["inner_type"],
            json!(["number", "string"])
        );
        assert_eq!(tree["body"][1]["export"]["body"][0]["name"], "Inner");
        assert_eq!(tree["body"][2]["name"], "tail");
        assert_eq!(
            parser.errors,
            vec![
                json!({"message":"Expected variable name: number","position":19,"line":4,"column":9})
            ]
        );
    }

    #[test]
    fn declaration_without_a_name_returns_a_parser_diagnostic() {
        let source = "vim9script\nvar";
        let mut parser = Parser::new(crate::tokenize(source), source);
        let tree = parser.parse_program();
        assert_eq!(tree["body"].as_array().unwrap().len(), 1);
        assert_eq!(parser.errors.len(), 1);
        assert_eq!(
            parser.errors[0]["message"],
            "Expected variable name: end of input"
        );
    }
}
