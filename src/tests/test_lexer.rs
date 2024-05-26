use super::super::lexer::*;
use std::fs;

const TEST_DATA: &str = "src/tests/test_data/";

/* Stage 1 Valid */
#[test]
fn lex_return_2() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/valid/return_2.c").unwrap();
    let actual = lex(&contents);
    let expected: [Token; 9] = [
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(2),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_spaces() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/valid/spaces.c").unwrap();
    let actual = lex(&contents);
    let expected: [Token; 9] = [
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_multidigit() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/valid/multi_digit.c").unwrap();
    let actual = lex(&contents);
    let expected: [Token; 9] = [
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(100),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_newlines() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/valid/newlines.c").unwrap();
    let actual = lex(&contents);
    let expected: [Token; 9] = [
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_no_newlines() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/valid/no_newlines.c").unwrap();
    let actual = lex(&contents);
    let expected: [Token; 9] = [
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

/* Stage 1 Invalid */
#[test]
fn lex_missing_paren() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/invalid/missing_paren.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_missing_retval() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/invalid/missing_retval.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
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
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/invalid/no_brace.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(0),
        Token::Semicolon
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_no_semicolon() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/invalid/no_semicolon.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(0),
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_no_space() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/invalid/no_space.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier(String::from("return0")),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_wrong_case() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_1/invalid/wrong_case.c").unwrap();
    let actual = lex(&contents);
    let expected: Vec<Token> = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier(String::from("RETURN")),
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

/* Stage 2 Valid */
#[test]
fn lex_bitwise() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/bitwise.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('~'),
        Token::Integer(12),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_bitwise_zero() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/bitwise_zero.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('~'),
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_neg() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/neg.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('-'),
        Token::Integer(5),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_nested_ops() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/nested_ops.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('!'),
        Token::UnaryOperator('-'),
        Token::Integer(3),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_nested_ops_2() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/nested_ops_2.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('-'),
        Token::UnaryOperator('~'),
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_not_five() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/not_five.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('!'),
        Token::Integer(5),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_not_zero() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/valid/not_zero.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('!'),
        Token::Integer(0),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

/* Stage 2 Invalid */
#[test]
fn lex_missing_const() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/invalid/missing_const.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('!'),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_missing_semicolon() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/invalid/missing_semicolon.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('!'),
        Token::Integer(5),
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_nested_missing_const() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/invalid/nested_missing_const.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::UnaryOperator('!'),
        Token::UnaryOperator('~'),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}

#[test]
fn lex_wrong_order() {
    let contents = fs::read_to_string(TEST_DATA.to_string() + "stage_2/invalid/wrong_order.c").unwrap();
    let actual = lex(&contents);
    let expected = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(4),
        Token::UnaryOperator('-'),
        Token::Semicolon,
        Token::CloseBrace
    ];
    assert_eq!(actual, expected);
}
