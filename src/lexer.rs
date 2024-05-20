#[derive(Debug, PartialEq)]
pub enum Tokens {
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

pub fn lex(input: &str) -> Vec<Tokens> {
    let mut tokens: Vec<Tokens> = Vec::new();
    let mut token_builder: String = String::from("");

    for character in input.chars() {
        let next: Option<Tokens> = match character {
            '{' => Some(Tokens::OpenBrace),
            '}' => Some(Tokens::CloseBrace),
            '(' => Some(Tokens::OpenParenthesis),
            ')' => Some(Tokens::CloseParenthesis),
            ';' => Some(Tokens::Semicolon),
            _ => None
        };

        if next.is_none() {
            if character.is_alphanumeric() {
                token_builder.push(character);
                continue;
            } else {
                lex_token_builder(&token_builder, &mut tokens);
                token_builder.clear();
                continue;
            }
        }

        if next.is_some() {
            lex_token_builder(&token_builder, &mut tokens);
            token_builder.clear();
            tokens.push(next.unwrap());
            continue;
        }
    }

    lex_token_builder(&token_builder, &mut tokens);
    tokens
}

fn lex_token_builder(word: &str, tokens: &mut Vec<Tokens>) {
    if word.len() == 0 {
        return;
    }

    if word == "int" {
        tokens.push(Tokens::DataType);
    } else if word == "return" {
        tokens.push(Tokens::Return);
    } else {
        match word.parse::<u64>() {
            Ok(_) => tokens.push(Tokens::Integer),
            Err(_) => tokens.push(Tokens::Identifier)
        }
    }
}
