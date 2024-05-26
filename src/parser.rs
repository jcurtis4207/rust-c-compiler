use super::lexer::Token;
use std::collections::VecDeque;

/*
<program> ::= <function>
<function> ::= "int" <id> "(" ")" "{" <statement> "}"
<statement> ::= "return" <exp> ";"
<exp> ::= <int> | <unary_op> <exp>
*/

#[derive(Debug, PartialEq)]
pub enum Expression {
    Expression { value: Token },
    UnaryOperation { operator: Token, exp: Box<Expression> }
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
    let data_type: Token = verify_token_type(get_next_token(tokens), "DataType");
    let function_name: Token = verify_token_type(get_next_token(tokens), "Identifier");
    verify_token_type(get_next_token(tokens), "OpenParenthesis");
    verify_token_type(get_next_token(tokens), "CloseParenthesis");
    verify_token_type(get_next_token(tokens), "OpenBrace");
    let statement: Statement = parse_statement(tokens);
    verify_token_type(get_next_token(tokens), "CloseBrace");
    Function {
        data_type: data_type,
        function_name: function_name,
        statement: statement
    }
}

fn parse_statement(tokens: &mut VecDeque<Token>) -> Statement {
    let ret: Token = verify_token_type(get_next_token(tokens), "Return");
    let exp: Expression = parse_expression(tokens);
    verify_token_type(get_next_token(tokens), "Semicolon");
    Statement {
        ret: ret,
        exp: exp
    }
}

fn parse_expression(tokens: &mut VecDeque<Token>) -> Expression {
    let tok = get_next_token(tokens);
    if tok.to_string() == "Integer" {
        Expression::Expression {
            value: tok
        }
    } else if tok.to_string() == "UnaryOperator" {
        let inner_exp = parse_expression(tokens);
        Expression::UnaryOperation {
            operator: tok,
            exp: Box::new(inner_exp)
        }
    } else {
        panic!("Expected integer or unary operator")
    }
}

fn get_next_token(tokens: &mut VecDeque<Token>) -> Token {
    match tokens.pop_front() {
        Some(x) => x,
        _ => panic!("Unexpected end of tokens")
    }
}

fn verify_token_type(token: Token, expected_type: &str) -> Token {
    if token.to_string() != expected_type {
        panic!("Token {} was not expected type {}", token, expected_type);
    } else {
        token
    }
}
