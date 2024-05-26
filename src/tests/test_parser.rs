use super::super::lexer::*;
use super::super::parser::*;

/* Stage 1 */
#[test]
fn parse_return_2() {
    let tokens: Vec<Token> = vec![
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
    let expected = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::Expression {
                    value: Token::Integer(2)
                }
            }
        }
    };
    let program = parse(tokens);
    assert_eq!(program, expected);
}

#[test]
#[should_panic(expected = "OpenBrace was not expected type CloseParenthesis")]
fn parse_missing_paren() {
    let tokens = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(2),
        Token::Semicolon,
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Expected integer or unary operator")]
fn parse_missing_ret_val() {
    let tokens = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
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
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(2),
        Token::Semicolon
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "CloseBrace was not expected type Semicolon")]
fn parse_no_semicolon() {
    let tokens = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Return,
        Token::Integer(2),
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Identifier was not expected type Return")]
fn parse_no_space() {
    let tokens = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier(String::from("main")),
        Token::Semicolon,
        Token::CloseBrace
    ];
    parse(tokens);
}

#[test]
#[should_panic(expected = "Identifier was not expected type Return")]
fn parse_wrong_case() {
    let tokens = vec![
        Token::DataType(String::from("int")),
        Token::Identifier(String::from("main")),
        Token::OpenParenthesis,
        Token::CloseParenthesis,
        Token::OpenBrace,
        Token::Identifier(String::from("main")),
        Token::Integer(2),
        Token::Semicolon,
        Token::CloseBrace
    ];
    parse(tokens);
}

/* Stage 2 */
#[test]
fn parse_bitwise() {
    let tokens: Vec<Token> = vec![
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
    let expected = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('~'),
                    exp: Box::new(Expression::Expression {
                        value: Token::Integer(12)
                    })
                }
            }
        }
    };
    let program = parse(tokens);
    assert_eq!(program, expected);
}

#[test]
fn parse_neg() {
    let tokens: Vec<Token> = vec![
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
    let expected = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('-'),
                    exp: Box::new(Expression::Expression {
                        value: Token::Integer(5)
                    })
                }
            }
        }
    };
    let program = parse(tokens);
    assert_eq!(program, expected);
}

#[test]
fn parse_not_zero() {
    let tokens: Vec<Token> = vec![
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
    let expected = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('!'),
                    exp: Box::new(Expression::Expression {
                        value: Token::Integer(0)
                    })
                }
            }
        }
    };
    let program = parse(tokens);
    assert_eq!(program, expected);
}

#[test]
fn parse_nested_ops() {
    let tokens: Vec<Token> = vec![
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
    let expected = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('!'),
                    exp: Box::new(Expression::UnaryOperation {
                        operator: Token::UnaryOperator('-'),
                        exp: Box::new(Expression::Expression {
                            value: Token::Integer(3)
                        })
                    })
                }
            }
        }
    };
    let program = parse(tokens);
    assert_eq!(program, expected);
}

#[test]
#[should_panic(expected = "Expected integer or unary operator")]
fn parse_missing_const() {
    let tokens = vec![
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
    parse(tokens);
}

#[test]
#[should_panic(expected = "Token CloseBrace was not expected type Semicolon")]
fn parse_missing_semicolon() {
    let tokens = vec![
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
    parse(tokens);
}

#[test]
#[should_panic(expected = "Expected integer or unary operator")]
fn parse_nested_missing_const() {
    let tokens = vec![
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
    parse(tokens);
}

#[test]
#[should_panic(expected = "Token UnaryOperator was not expected type Semicolon")]
fn parse_wrong_order() {
    let tokens = vec![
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
    parse(tokens);
}
