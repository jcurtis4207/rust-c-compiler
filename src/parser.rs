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
        id: Token,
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
    let data_type: Token = verify_token(tokens, Token::DataType);
    let id: Token = verify_token(tokens, Token::Identifier);
    verify_token(tokens, Token::OpenParenthesis);
    verify_token(tokens, Token::CloseParenthesis);
    verify_token(tokens, Token::OpenBrace);
    let statement: Symbol = parse_statement(tokens);
    verify_token(tokens, Token::CloseBrace);
    Symbol::Function {
        data_type: data_type,
        id: id,
        statement: Box::new(statement)
    }
}

fn parse_statement(tokens: &mut VecDeque<Token>) -> Symbol {
    let ret: Token = verify_token(tokens, Token::Return);
    let exp: Symbol = parse_expression(tokens);
    verify_token(tokens, Token::Semicolon);
    Symbol::Statement {
        ret: ret,
        exp: Box::new(exp)
    }
}

fn parse_expression(tokens: &mut VecDeque<Token>) -> Symbol {
    let value: Token = verify_token(tokens, Token::Integer);
    Symbol::Expression {
        value: value
    }
}

fn verify_token(tokens: &mut VecDeque<Token>, expected_type: Token) -> Token {
    let token: Token = match tokens.pop_front() {
        Some(x) => x,
        _ => panic!("Unexpected end of tokens")
    };
    if token != expected_type {
        panic!("Token {:?} was not expected type {:?}", token, expected_type);
    } else {
        token
    }
}
