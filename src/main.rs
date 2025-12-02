enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}
struct Expression {
    left: i32,
    operator: Operator,
    right: i32,
}

impl Expression {
    fn evaluate(&self) -> Option<i32> {
        match self.operator {
            Operator::Add => Some(self.left + self.right),
            Operator::Subtract => Some(self.left - self.right),
            Operator::Multiply => Some(self.left * self.right),
            Operator::Divide => {
                if self.right == 0 {
                    None
                } else {
                    Some(self.left / self.right)
                }
            }
        }
    }
}

fn parse_expression(input: &str) -> Option<Expression> {
    let mut operator_index: Option<usize> = None;

    let bytes: &[u8] = input.as_bytes();
    for i in 0..bytes.len() {
        let ch: char = bytes[i] as char;

        if ch == '+' || ch == '-' || ch == '*' || ch == '/' {
            operator_index = Some(i);
            break;
        }
    }

    let op_index: usize = operator_index?;

    let left_slice: &str = &input[..op_index];
    let right_slice: &str = &input[op_index + 1..];

    let operator_char: char = bytes[op_index] as char;

    let operator: Operator = match operator_char {
        '+' => Operator::Add,
        '-' => Operator::Subtract,
        '*' => Operator::Multiply,
        '/' => Operator::Divide,
        _ => return None,
    };

    let left_num: i32 = left_slice.parse().ok()?;
    let right_num: i32 = right_slice.parse().ok()?;

    Some(Expression {
        left: left_num,
        operator,
        right: right_num,
    })
}

use std::io;

fn main() {
    loop {
        println!("Enter an arithmetic expression (like 12+3):");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed TO Read Input");

        let trimmed: &str = input.trim();

        if trimmed == "exit" {
            println!("goodby!");
            break;
        }

        if let Some(expr) = parse_expression(trimmed) {
            println!("Parsed successfully!");
            println!("left = {}", expr.left);
            println!("right = {}", expr.right);
            if let Some(result) = expr.evaluate() {
                println!("result = {}", result)
            } else {
                println!("invalid evaluation");
            }
        } else {
            println!("Invalid expression");
        }

        println!("")
    }
}
