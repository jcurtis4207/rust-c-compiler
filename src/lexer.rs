use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Token {
    OpenBrace,
    CloseBrace,
    OpenParenthesis,
    CloseParenthesis,
    Semicolon,
    DataType(String),
    Return,
    Identifier(String),
    Integer(u64),
    UnaryOperator(char)
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name: String = format!("{:?}", self);
        let output: &str = if name.ends_with(')') {
            name.split('(').next().unwrap()
        } else {
            &name
        };
        write!(f, "{output}")
    }
}

impl Token {
    pub fn get_string(&self) -> &str {
        match self {
            Token::DataType(x) => x,
            Token::Identifier(x) => x,
            _ => panic!("Expected token with string value")
        }
    }

    pub fn get_integer(&self) -> u64 {
        match self {
            Token::Integer(x) => *x,
            _ => panic!("Expected token with integer value")
        }
    }

    pub fn get_char(&self) -> char {
        match self {
            Token::UnaryOperator(x) => *x,
            _ => panic!("Expected token with char value")
        }
    }
}

pub fn lex(input: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut token_builder: String = String::from("");

    for character in input.chars() {
        let control_char: Option<Token> = lex_character(character);

        if control_char.is_none() && character.is_alphanumeric() {
            token_builder.push(character);
            continue;
        }

        lex_token_builder(&token_builder, &mut tokens);
        token_builder.clear();

        if control_char.is_some() {
            tokens.push(control_char.unwrap());
        }
    }

    lex_token_builder(&token_builder, &mut tokens);
    tokens
}

fn lex_character(character: char) -> Option<Token>{
    match character {
        '{' => Some(Token::OpenBrace),
        '}' => Some(Token::CloseBrace),
        '(' => Some(Token::OpenParenthesis),
        ')' => Some(Token::CloseParenthesis),
        ';' => Some(Token::Semicolon),
        '-' => Some(Token::UnaryOperator('-')),
        '~' => Some(Token::UnaryOperator('~')),
        '!' => Some(Token::UnaryOperator('!')),
        _ => None
    }
}

fn lex_token_builder(word: &str, tokens: &mut Vec<Token>) {
    if word.len() == 0 {
        return;
    } else if word == "int" {
        tokens.push(Token::DataType(String::from(word)));
    } else if word == "return" {
        tokens.push(Token::Return);
    } else {
        match word.parse::<u64>() {
            Ok(x) => tokens.push(Token::Integer(x)),
            Err(_) => tokens.push(Token::Identifier(word.to_string()))
        }
    }
}
