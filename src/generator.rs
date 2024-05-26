use super::parser::*;
use std::fs::File;
use std::io::Write;

const INDENT: &str = "    ";
const GNU_STACK: &str = ".section        .note.GNU-stack,\"\",@progbits\n";

pub fn generate(program: Program, file_path: &str) {
    let function: Function = program.function;
    let contents = generate_function(function);
    write_assembly_file(&contents, file_path);
}

fn generate_function(function: Function) -> String {
    // ignoring data type for now
    let function_name: &str = function.function_name.get_string();
    let ret_val: u64 = function.statement.exp.value.get_integer();

    let mut contents = format!("{INDENT}.globl {function_name}\n");
    contents += &format!("{function_name}:\n");
    contents += &format!("{INDENT}movl    ${ret_val}, %eax\n");
    contents += &format!("{INDENT}ret\n");
    contents += GNU_STACK;
    contents
}

fn write_assembly_file(content: &str, path: &str) {
    let mut file = File::create(path).unwrap();
    file.write_all(content.as_bytes()).unwrap();
}
