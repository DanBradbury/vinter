use vinter_lexer::tokenize;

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
