#[cfg(test)]
#[path = "tests/lib.rs"]
mod tests;

use std::fs;

mod lexer;
mod parser;
mod generator;

const SRC_FILE: &str = "src/tests/test_data/stage_2/valid/not_zero.c";
const OUTPUT_FILE: &str = "target/assembly.s";

fn main() {
    let contents = fs::read_to_string(SRC_FILE).expect("Failed to read file");
    let tokens = lexer::lex(&contents);
    let program = parser::parse(tokens);
    generator::generate(program, OUTPUT_FILE);
}
