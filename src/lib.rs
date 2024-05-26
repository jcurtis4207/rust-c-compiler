#[cfg(test)]
#[path = "tests/lib.rs"]
mod tests;

use std::fs;

mod lexer;
mod parser;
mod generator;

pub fn compile(src_file: &str, output_file: &str) {
    let contents = fs::read_to_string(src_file).expect("Failed to read file");
    let tokens = lexer::lex(&contents);
    let program = parser::parse(tokens);
    generator::generate(program, output_file);
}
