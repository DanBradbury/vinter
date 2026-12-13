use serde_json::{json, Value};
use vinter_lexer::{parse, tokenize};

fn check_cases(cases: &str, actual: impl Fn(&str) -> Value) {
    for line in cases.lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        let source = case["source"].as_str().unwrap();
        assert_eq!(actual(source), case["expected"], "input: {source}");
    }
}

#[test]
fn parser_regressions() {
    check_cases(include_str!("cases/parser.jsonl"), parse);
}

#[test]
fn lexer_regressions() {
    check_cases(include_str!("cases/lexer.jsonl"), |source| {
        tokenize(source)
            .into_iter()
            .map(|token| {
                let mut value = json!({
                    "type": token.kind, "value": token.value,
                    "line": token.line, "column": token.column
                });
                if let Some(arguments) = token.arguments {
                    value["arguments"] = json!(arguments);
                }
                value
            })
            .collect()
    });
}
