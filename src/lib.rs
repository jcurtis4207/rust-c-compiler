#[cfg(test)]
#[path = "tests/lib.rs"]
mod tests;

use std::fs;
use std::io::Write;

mod lexer;
mod parser;
mod generator;

pub fn compile(src_file: &str, output_file: &str) {
    let contents = fs::read_to_string(src_file).expect("Failed to read file");
    let tokens = lexer::lex(&contents);
    let program = parser::parse(tokens);
    let contents = generator::generate(program);
    let mut file = fs::File::create(output_file).unwrap();
    file.write_all(contents.as_bytes()).unwrap();
}
