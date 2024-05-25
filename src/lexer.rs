#[derive(Debug, PartialEq)]
pub enum Token {
    OpenBrace,
    CloseBrace,
    OpenParenthesis,
    CloseParenthesis,
    Semicolon,
    DataType,
    Return,
    Identifier,
    Integer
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
        _ => None
    }
}

fn lex_token_builder(word: &str, tokens: &mut Vec<Token>) {
    if word.len() == 0 {
        return;
    } else if word == "int" {
        tokens.push(Token::DataType);
    } else if word == "return" {
        tokens.push(Token::Return);
    } else {
        match word.parse::<u64>() {
            Ok(_) => tokens.push(Token::Integer),
            Err(_) => tokens.push(Token::Identifier)
        }
    }
}
