use super::lexer::Token;
use std::collections::VecDeque;

/*
<program> ::= <function>
<function> ::= "int" <id> "(" ")" "{" <statement> "}"
<statement> ::= "return" <exp> ";"
<exp> ::= <int>
*/

#[derive(Debug, PartialEq)]
pub struct Expression {
    pub value: Token
}
#[derive(Debug, PartialEq)]
pub struct Statement {
    pub ret: Token,
    pub exp: Expression
}
#[derive(Debug, PartialEq)]
pub struct Function {
    pub data_type: Token,
    pub function_name: Token,
    pub statement: Statement
}
#[derive(Debug, PartialEq)]
pub struct Program {
    pub function: Function
}

pub fn parse(input: Vec<Token>) -> Program {
    let mut tokens: VecDeque<Token> = VecDeque::from(input);
    let function: Function = parse_function(&mut tokens);
    Program {
        function: function
    }
}

fn parse_function(tokens: &mut VecDeque<Token>) -> Function {
    let data_type: Token = verify_token(tokens, "DataType");
    let function_name: Token = verify_token(tokens, "Identifier");
    verify_token(tokens, "OpenParenthesis");
    verify_token(tokens, "CloseParenthesis");
    verify_token(tokens, "OpenBrace");
    let statement: Statement = parse_statement(tokens);
    verify_token(tokens, "CloseBrace");
    Function {
        data_type: data_type,
        function_name: function_name,
        statement: statement
    }
}

fn parse_statement(tokens: &mut VecDeque<Token>) -> Statement {
    let ret: Token = verify_token(tokens, "Return");
    let exp: Expression = parse_expression(tokens);
    verify_token(tokens, "Semicolon");
    Statement {
        ret: ret,
        exp: exp
    }
}

fn parse_expression(tokens: &mut VecDeque<Token>) -> Expression {
    let value: Token = verify_token(tokens, "Integer");
    Expression {
        value: value
    }
}

fn verify_token(tokens: &mut VecDeque<Token>, expected_type: &str) -> Token {
    let token: Token = match tokens.pop_front() {
        Some(x) => x,
        _ => panic!("Unexpected end of tokens")
    };
    if token.to_string() != expected_type {
        panic!("Token {} was not expected type {}", token, expected_type);
    } else {
        token
    }
}
