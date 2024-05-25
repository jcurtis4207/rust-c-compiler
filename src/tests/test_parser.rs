use super::super::lexer::*;
use super::super::parser::*;

#[test]
fn parse_return_2() {
    let tokens = vec![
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
    let expected = Symbol::Program {
        function: Box::new(Symbol::Function {
            data_type: Token::DataType,
            id: Token::Identifier,
            statement: Box::new(Symbol::Statement {
                ret: Token::Return,
                exp: Box::new(Symbol::Expression {
                    value: Token::Integer
                })
            })
        })
    };
    let program = parse(tokens);
    assert_eq!(program, expected);
}

#[test]
#[should_panic(expected = "OpenBrace was not expected type CloseParenthesis")]
fn parse_missing_paren() {
    let tokens = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer,
        Token::Semicolon,
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Semicolon was not expected type Integer")]
fn parse_missing_ret_val() {
    let tokens = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Semicolon,
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Unexpected end of tokens")]
fn parse_no_brace() {
    let tokens = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer,
        Token::Semicolon
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "CloseBrace was not expected type Semicolon")]
fn parse_no_semicolon() {
    let tokens = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer,
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Identifier was not expected type Return")]
fn parse_no_space() {
    let tokens = vec![
        Token::DataType,
        Token::Identifier,
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier,
        Token::Semicolon,
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Identifier was not expected type Return")]
fn parse_wrong_case() {
    let tokens = vec![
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
    parse(tokens);
}