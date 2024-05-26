use super::lexer::Token;
use std::collections::VecDeque;

/*
<program> ::= <function>
<function> ::= "int" <id> "(" ")" "{" <statement> "}"
<statement> ::= "return" <exp> ";"
<exp> ::= <int>
*/

#[derive(Debug, PartialEq)]
pub enum Symbol {
    Expression {
        value: Token
    },
    Statement {
        ret: Token,
        exp: Box<Symbol>
    },
    Function {
        data_type: Token,
        function_name: Token,
        statement: Box<Symbol>
    },
    Program {
        function: Box<Symbol>
    }
}

pub fn parse(input: Vec<Token>) -> Symbol {
    let mut tokens: VecDeque<Token> = VecDeque::from(input);
    let function: Symbol = parse_function(&mut tokens);
    Symbol::Program {
        function: Box::new(function)
    }
}

fn parse_function(tokens: &mut VecDeque<Token>) -> Symbol {
    let data_type: Token = verify_token(tokens, "DataType");
    let function_name: Token = verify_token(tokens, "Identifier");
    verify_token(tokens, "OpenParenthesis");
    verify_token(tokens, "CloseParenthesis");
    verify_token(tokens, "OpenBrace");
    let statement: Symbol = parse_statement(tokens);
    verify_token(tokens, "CloseBrace");
    Symbol::Function {
        data_type: data_type,
        function_name: function_name,
        statement: Box::new(statement)
    }
}

fn parse_statement(tokens: &mut VecDeque<Token>) -> Symbol {
    let ret: Token = verify_token(tokens, "Return");
    let exp: Symbol = parse_expression(tokens);
    verify_token(tokens, "Semicolon");
    Symbol::Statement {
        ret: ret,
        exp: Box::new(exp)
    }
}

fn parse_expression(tokens: &mut VecDeque<Token>) -> Symbol {
    let value: Token = verify_token(tokens, "Integer");
    Symbol::Expression {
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
