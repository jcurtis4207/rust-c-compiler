use super::parser::*;
use std::fs::File;
use std::io::Write;

const INDENT: &str = "    ";
pub const GNU_STACK: &str = ".section        .note.GNU-stack,\"\",@progbits\n";

pub fn generate(program: Program, file_path: &str) {
    let function: Function = program.function;
    let contents: String = generate_function(function);
    write_assembly_file(&contents, file_path);
}

pub fn generate_function(function: Function) -> String {
    // ignoring data type for now
    let function_name: &str = function.function_name.get_string();
    let mut contents: String = format!("{INDENT}.globl {function_name}\n");
    contents += &format!("{function_name}:\n");
    contents += &generate_return_value(function.statement.exp);
    contents += &format!("{INDENT}ret\n");
    contents += GNU_STACK;
    contents
}

fn generate_return_value(exp: Expression) -> String {
    match exp {
        Expression::Expression { value } => {
            format!("{INDENT}movl    ${}, %eax\n", value.get_integer())
        },
        Expression::UnaryOperation { operator, exp } => {
            let ret_val: String = generate_return_value(*exp);
            match operator.get_char() {
                '-' => format!("{ret_val}{INDENT}neg    %eax\n"),
                '~' => format!("{ret_val}{INDENT}not    %eax\n"),
                '!' => {
                    let mut logic_not = format!("{ret_val}{INDENT}cmpl    $0, %eax\n");
                    logic_not += &format!("{INDENT}movl    $0, %eax\n");
                    logic_not += &format!("{INDENT}sete    %al\n");
                    logic_not
                }
                _ => panic!("Unexpected unary operator")
            }
        }
    }
}

fn write_assembly_file(content: &str, path: &str) {
    let mut file: File = File::create(path).unwrap();
    file.write_all(content.as_bytes()).unwrap();
}
