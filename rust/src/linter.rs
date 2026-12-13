use crate::parse;
use serde_json::Value;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Error,
    Warning,
    Rule(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub kind: Kind,
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub position: Option<usize>,
}

/// A project rule receives the parsed syntax tree and reports findings in source order.
pub trait Rule {
    fn id(&self) -> &str;
    fn check(&self, ast: &Value) -> Vec<Finding>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Default)]
pub struct Linter {
    pub ignored_rules: HashSet<String>,
    rules: Vec<Box<dyn Rule>>,
}

const RULES: [&str; 6] = [
    "missing-vim9script-declaration",
    "missing-type-annotation",
    "prefer-def-over-function",
    "missing-return-type",
    "missing-param-type",
    "use-full-name",
];

// Indices correspond to rule registration order in RULES.
const HEADER: usize = 0;
const VARIABLE_TYPE: usize = 1;
const LEGACY_FUNCTION: usize = 2;
const RETURN_TYPE: usize = 3;
const PARAM_TYPE: usize = 4;
const EXECUTE_SPELLING: usize = 5;

fn number(value: &Value) -> usize {
    value.as_u64().unwrap_or_default() as usize
}
fn name(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

impl Linter {
    pub fn register_rule(&mut self, rule: impl Rule + 'static) {
        self.rules.push(Box::new(rule));
    }

    pub fn lint(&self, source: &str) -> Vec<Diagnostic> {
        let parsed = parse(source);
        let mut issues = Vec::new();
        for (key, kind) in [("errors", Kind::Error), ("warnings", Kind::Warning)] {
            for issue in parsed[key].as_array().into_iter().flatten() {
                issues.push(Diagnostic {
                    kind: kind.clone(),
                    message: name(&issue["message"]).into(),
                    line: number(&issue["line"]),
                    column: number(&issue["column"]),
                    position: issue["position"].as_u64().map(|n| n as usize),
                });
            }
        }
        let ast = &parsed["ast"];
        // The Ruby CLI groups findings by rule and preserves AST traversal order within each group.
        let mut groups: [Vec<Diagnostic>; 6] = Default::default();
        let enabled = RULES.map(|id| !self.ignored_rules.contains(id));
        let mut emit = |index: usize, message: String, line: usize, column: usize| {
            groups[index].push(Diagnostic {
                kind: Kind::Rule(RULES[index].into()),
                message,
                line,
                column,
                position: None,
            });
        };
        if enabled[HEADER] && ast["body"][0]["type"] != "vim9script_declaration" {
            emit(
                HEADER,
                "File should start with vim9script declaration".into(),
                1,
                1,
            );
        }
        let mut nodes = vec![ast];
        while let Some(node) = nodes.pop() {
            match node {
                Value::Array(items) => nodes.extend(items.iter().rev().filter(|v| v.is_object())),
                Value::Object(fields) => {
                    let line = number(&node["line"]);
                    let col = number(&node["column"]);
                    match name(&node["type"]) {
                        "variable_declaration"
                            if enabled[VARIABLE_TYPE]
                                && node["var_type_annotation"].is_null()
                                && node["var_type"] != "const" =>
                        {
                            emit(
                                VARIABLE_TYPE,
                                format!(
                                    "Variable {} should have a type annotation",
                                    name(&node["name"])
                                ),
                                line,
                                col,
                            )
                        }
                        "legacy_function" if enabled[LEGACY_FUNCTION] => emit(
                            LEGACY_FUNCTION,
                            format!("Use def for {}", name(&node["name"])),
                            line,
                            col,
                        ),
                        "def_function" => {
                            if enabled[RETURN_TYPE] && node["return_type"].is_null() {
                                emit(
                                    RETURN_TYPE,
                                    format!(
                                        "Function {} should have a return type annotation",
                                        name(&node["name"])
                                    ),
                                    line,
                                    col,
                                );
                            }
                            if enabled[PARAM_TYPE] {
                                for param in node["params"].as_array().into_iter().flatten() {
                                    if param["type"] == "parameter" && param["param_type"].is_null()
                                    {
                                        emit(
                                            PARAM_TYPE,
                                            format!(
                                                "Parameter {} should have a type annotation",
                                                name(&param["name"])
                                            ),
                                            number(&param["line"]),
                                            number(&param["column"]),
                                        );
                                    }
                                }
                            }
                        }
                        "exec_command"
                            if enabled[EXECUTE_SPELLING]
                                && !name(&node["value"]).starts_with("execute") =>
                        {
                            emit(
                                EXECUTE_SPELLING,
                                "Use of execute command should use the full name".into(),
                                line,
                                0,
                            )
                        }
                        _ => {}
                    }
                    nodes.extend(
                        fields
                            .values()
                            .rev()
                            .filter(|v| v.is_object() || v.is_array()),
                    );
                }
                _ => {}
            }
        }
        issues.extend(groups.into_iter().flatten());
        for rule in &self.rules {
            if self.ignored_rules.contains(rule.id()) {
                continue;
            }
            issues.extend(rule.check(ast).into_iter().map(|finding| Diagnostic {
                kind: Kind::Rule(rule.id().into()),
                line: finding.line,
                column: finding.column,
                message: finding.message,
                position: None,
            }));
        }
        issues
    }
}
