#[cfg(test)]
#[path = "tests/lib.rs"]
mod tests;

use std::fs;

mod lexer;
mod parser;

const SRC_FILE: &str = "src/tests/test_data/stage1/return_2.c";

fn main() {
    let contents = fs::read_to_string(SRC_FILE).expect("Failed to read file");
    let tokens = lexer::lex(&contents);
    let program = parser::parse(tokens);
    dbg!(program);
}
