use std::path::Path;
use std::process::Command;
use vinter_lexer::tokenize;

fn run_ruby_test(script: &str, binary: &str) {
    let harness = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(script);
    let output = Command::new("ruby")
        .arg(harness)
        .arg(binary)
        .output()
        .expect("the reference lexer comparison requires Ruby on PATH");

    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn matches_ruby_on_corpus_and_edge_cases() {
    run_ruby_test("lexer_parity.rb", env!("CARGO_BIN_EXE_vinter-lex"));
}

#[test]
fn matches_ruby_cli_diagnostics_and_exit_codes() {
    run_ruby_test("cli_parity.rb", env!("CARGO_BIN_EXE_vinter-lex"));
}

#[test]
fn handles_compound_assignment_without_a_left_operand() {
    let tokens = tokenize("+= 1");
    let actual: Vec<_> = tokens
        .iter()
        .map(|token| (token.kind, token.value, token.line, token.column))
        .collect();
    assert_eq!(
        actual,
        [("compound_operator", "+=", 1, 1), ("number", "1", 1, 4)]
    );
}

#[test]
fn tracks_character_columns_after_a_unicode_string_and_crlf() {
    let tokens = tokenize("vim9script\r\nvar x = '🙂é' .. 3");
    let actual: Vec<_> = tokens
        .iter()
        .map(|token| (token.kind, token.value, token.line, token.column))
        .collect();
    assert_eq!(
        actual,
        [
            ("keyword", "vim9script", 1, 1),
            ("keyword", "var", 2, 1),
            ("identifier", "x", 2, 5),
            ("operator", "=", 2, 7),
            ("string", "'🙂é'", 2, 9),
            ("operator", "..", 2, 14),
            ("number", "3", 2, 17)
        ]
    );
}

#[test]
fn keeps_terminal_mapping_arguments_and_the_following_command() {
    let tokens = tokenize("tmap <Esc> a\\|b | echo 2");
    assert_eq!(tokens.len(), 4);
    assert_eq!(tokens[0].kind, "terminal_mapping");
    assert_eq!(tokens[0].value, "tmap");
    assert_eq!(tokens[0].arguments, Some(" <Esc> a\\|b "));
    assert_eq!(tokens[1].arguments, None);
    assert_eq!((tokens[1].value, tokens[1].column), ("|", 17));
    assert_eq!(tokens[2].value, "echo");
}

#[test]
fn standalone_matches_ruby_cli() {
    run_ruby_test("standalone_parity.rb", env!("CARGO_BIN_EXE_vinter"));
}
