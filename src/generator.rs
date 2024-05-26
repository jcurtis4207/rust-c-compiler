use super::parser::Symbol;
use super::lexer::Token;
use std::fs::File;
use std::io::Write;

const INDENT: &str = "    ";
const GNU_STACK: &str = ".section        .note.GNU-stack,\"\",@progbits\n";

pub fn generate(program: Symbol, file_path: &str) {
    let function = match program {
        Symbol::Program{function} => *function,
        _ => panic!("Expected Program symbol")
    };
    let contents = generate_function(function);
    write_assembly_file(&contents, file_path);
}

fn generate_function(function: Symbol) -> String {
    // ignoring data type for now
    let (function_id, statement) = match function {
        Symbol::Function{data_type: _, function_name, statement} => (function_name, *statement),
        _ => panic!("Expected Function symbol")
    };
    let function_name = match function_id {
        Token::Identifier(x) => x,
        _ => panic!("Expected Identifier token")
    };
    let ret_val = match statement {
        Symbol::Statement{ret:_, exp} => match *exp {
            Symbol::Expression{value} => match value {
                Token::Integer(x) => x,
                _ => panic!("Expected Integer token")
            },
            _ => panic!("Expected Expression symbol")
        },
        _ => panic!("Expected Statement symbol")
    };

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
