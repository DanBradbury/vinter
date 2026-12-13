use serde_json::Value;
use vinter_lexer::{Finding, Kind, Linter, Rule};

struct NoVariables;

impl Rule for NoVariables {
    fn id(&self) -> &str {
        "no-variables"
    }

    fn check(&self, ast: &Value) -> Vec<Finding> {
        ast["body"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|node| node["type"] == "variable_declaration")
            .map(|node| Finding {
                message: format!("Unexpected variable {}", node["name"].as_str().unwrap()),
                line: node["line"].as_u64().unwrap() as usize,
                column: node["column"].as_u64().unwrap() as usize,
            })
            .collect()
    }
}

#[test]
fn native_rules_receive_the_tree_and_respect_ignore_rules() {
    let source = "vim9script\nvar count = 1";
    let mut linter = Linter::default();
    linter.register_rule(NoVariables);
    let issues = linter.lint(source);
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0].kind, Kind::Rule("missing-type-annotation".into()));
    let custom = &issues[1];
    assert_eq!(custom.kind, Kind::Rule("no-variables".into()));
    assert_eq!(custom.message, "Unexpected variable count");
    assert_eq!((custom.line, custom.column), (2, 1));

    linter
        .ignored_rules
        .extend(["no-variables".into(), "missing-type-annotation".into()]);
    assert!(linter.lint(source).is_empty());
}

#[test]
fn six_builtin_rules_have_stable_ids_and_order() {
    let source =
        "var count = 1\nfunction! Old()\nendfunction\ndef Greet(name)\nenddef\nexe 'echo 1'\n";
    let issues = Linter::default().lint(source);
    assert_eq!(
        issues.last().unwrap().message,
        "Use of execute command should use the full name"
    );
    let rules: Vec<_> = issues
        .iter()
        .map(|issue| match &issue.kind {
            Kind::Rule(id) => id.as_str(),
            _ => panic!("unexpected parser diagnostic: {issue:?}"),
        })
        .collect();
    assert_eq!(
        rules,
        [
            "missing-vim9script-declaration",
            "missing-type-annotation",
            "prefer-def-over-function",
            "missing-return-type",
            "missing-param-type",
            "use-full-name"
        ]
    );
}

#[test]
fn lints_the_script_fixtures() {
    let linter = Linter::default();
    for (name, expected) in [
        ("copilot_chat", 4),
        ("features", 15),
        ("invalid_vim9", 4),
        ("isolated", 1),
        ("legacy", 40),
        ("valid_vim9", 29),
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(format!("{name}.vim"));
        let source = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        assert_eq!(linter.lint(&source).len(), expected, "{name}");
    }
}
