use super::super::lexer::*;
use std::fs;

const EXPECTED_STAGE1: [Token; 9] = [
    Token::DataType,
    Token::Identifier,
    Token::OpenParenthesis,
    Token::CloseParenthesis,
    Token::OpenBrace,
    Token::Return,
    Token::Integer,
    Token::Semicolon,
    Token::CloseBrace
];

const STAGE1_PATH: &str = "src/tests/test_data/stage1/";
const STAGE1_INVALID_PATH: &str = "src/tests/test_data/stage1_invalid/";

/* Valid */
#[test]
fn lex_return_2() {
    let contents = fs::read_to_string(STAGE1_PATH.to_string() + "return_2.c").unwrap();
    let actual = lex(&contents);
    assert_eq!(actual, EXPECTED_STAGE1);
}

#[test]
fn lex_spaces() {
    let contents = fs::read_to_string(STAGE1_PATH.to_string() + "spaces.c").unwrap();
    let actual = lex(&contents);
    assert_eq!(actual, EXPECTED_STAGE1);
}

#[test]
fn lex_multidigit() {
    let contents = fs::read_to_string(STAGE1_PATH.to_string() + "multidigit.c").unwrap();
    let actual = lex(&contents);
    assert_eq!(actual, EXPECTED_STAGE1);
}

#[test]
fn lex_newlines() {
    let contents = fs::read_to_string(STAGE1_PATH.to_string() + "newlines.c").unwrap();
    let actual = lex(&contents);
    assert_eq!(actual, EXPECTED_STAGE1);
}

#[test]
fn lex_no_newlines() {
    let contents = fs::read_to_string(STAGE1_PATH.to_string() + "no_newlines.c").unwrap();
    let actual = lex(&contents);
    assert_eq!(actual, EXPECTED_STAGE1);
}

/* Invalid */
#[test]
fn lex_missing_paren() {
    let contents = fs::read_to_string(STAGE1_INVALID_PATH.to_string() + "missing_paren.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer,
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_missing_retval() {
    let contents = fs::read_to_string(STAGE1_INVALID_PATH.to_string() + "missing_retval.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_no_brace() {
    let contents = fs::read_to_string(STAGE1_INVALID_PATH.to_string() + "no_brace.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer,
        Token::Semicolon
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_no_semicolon() {
    let contents = fs::read_to_string(STAGE1_INVALID_PATH.to_string() + "no_semicolon.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_no_space() {
    let contents = fs::read_to_string(STAGE1_INVALID_PATH.to_string() + "no_space.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier,
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_wrong_case() {
    let contents = fs::read_to_string(STAGE1_INVALID_PATH.to_string() + "wrong_case.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier,
        Token::Integer,
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}
