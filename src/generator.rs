use super::parser::*;

const INDENT: &str = "    ";
pub const GNU_STACK: &str = ".section        .note.GNU-stack,\"\",@progbits\n";

#[derive(Debug)]
enum Code {
    Label(String),
    Instruction(String, Vec<String>)
}

impl Code {
    fn new(inst: &str, operands: Vec<&str>) -> Self {
        Self::Instruction(inst.to_string(), operands.iter().map(|op| op.to_string()).collect())
    }
}

pub fn generate(program: Program) -> String {
    let function: Function = program.function;
    let code: Vec<Code> = generate_function(function);
    let contents: String = code_to_string(code);
    contents
}

fn generate_function(function: Function) -> Vec<Code> {
    // ignoring data type for now
    let mut code: Vec<Code> = Vec::new();
    let function_name: &str = function.function_name.get_string();
    code.push(Code::new(".globl", vec![function_name]));
    code.push(Code::Label(function_name.into()));
    let ret_code: Vec<Code> = generate_return_value(function.statement.exp);
    code.extend(ret_code);
    code.push(Code::new("ret", vec![]));
    code
}

fn generate_return_value(exp: Expression) -> Vec<Code> {
    let mut code: Vec<Code> = Vec::new();
    match exp {
        Expression::Expression { value } => {
            code.push(Code::new("movl", vec![&format!("${}", value.get_integer()), "%eax"]));
        },
        Expression::UnaryOperation { operator, exp } => {
            let ret_val: Vec<Code> = generate_return_value(*exp);
            code.extend(ret_val);
            match operator.get_char() {
                '-' => code.push(Code::new("neg", vec!["%eax"])),
                '~' => code.push(Code::new("not", vec!["%eax"])),
                '!' => {
                    code.push(Code::new("cmpl", vec!["$0", "%eax"]));
                    code.push(Code::new("movl", vec!["$0", "%eax"]));
                    code.push(Code::new("sete", vec!["%al"]));
                }
                _ => panic!("Unexpected unary operator")
            }
        }
    }
    code
}

fn code_to_string(code: Vec<Code>) -> String {
    let mut contents = "".to_string();
    for line in code {
        let line_str = match line {
            Code::Label(x) => format!("{x}:\n"),
            Code::Instruction(inst, ops) => {
                let operands = ops.join(", ");
                match ops.len() {
                    0 => format!("{INDENT}{inst}\n"),
                    _ => format!("{INDENT}{inst}{INDENT}{operands}\n")
                }
            },
        };
        contents += &line_str;
    }
    contents += GNU_STACK;
    contents
}
