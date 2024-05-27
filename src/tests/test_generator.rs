use super::super::lexer::*;
use super::super::parser::*;
use super::super::generator::*;

#[test]
fn generate_return_2() {
    let program = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::Expression {
                    value: Token::Integer(2)
                }
            }
        }
    };
    let code = generate(program);
    let expected = String::from("    .globl    main
main:
    movl    $2, %eax
    ret\n") + GNU_STACK;
    assert_eq!(code, expected);
}

#[test]
fn generate_neg() {
    let program = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('-'),
                    exp: Box::new(Expression::Expression {
                        value: Token::Integer(5)
                    })
                }
            }
        }
    };
    let code = generate(program);
    let expected = String::from("    .globl    main
main:
    movl    $5, %eax
    neg    %eax
    ret\n") + GNU_STACK;
    assert_eq!(code, expected);
}

#[test]
fn generate_bitwise() {
    let program = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('~'),
                    exp: Box::new(Expression::Expression {
                        value: Token::Integer(12)
                    })
                }
            }
        }
    };
    let code = generate(program);
    let expected = String::from("    .globl    main
main:
    movl    $12, %eax
    not    %eax
    ret\n") + GNU_STACK;
    assert_eq!(code, expected);
}

#[test]
fn generate_not_zero() {
    let program = Program {
        function: Function {
            data_type: Token::DataType(String::from("int")),
            function_name: Token::Identifier(String::from("main")),
            statement: Statement {
                ret: Token::Return,
                exp: Expression::UnaryOperation {
                    operator: Token::UnaryOperator('!'),
                    exp: Box::new(Expression::Expression {
                        value: Token::Integer(0)
                    })
                }
            }
        }
    };
    let code = generate(program);
    let expected = String::from("    .globl    main
main:
    movl    $0, %eax
    cmpl    $0, %eax
    movl    $0, %eax
    sete    %al
    ret\n") + GNU_STACK;
    assert_eq!(code, expected);
}
