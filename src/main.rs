use std::env;

const SRC_FILE: &str = "src/tests/test_data/stage_2/valid/not_zero.c";
const OUTPUT_FILE: &str = "target/assembly.s";

fn main() {
    let args: Vec<String> = env::args().collect();

    let (src, output) = match args.len() {
        1 => (SRC_FILE.to_string(), OUTPUT_FILE.to_string()),
        2 => (args[1].clone(), OUTPUT_FILE.to_string()),
        _ => (args[1].clone(), args[2].clone())
    };

    rust_c_compiler::compile(&src, &output);
}
