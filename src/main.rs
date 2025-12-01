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

fn main() {
    if let Some(expr) = parse_expression("12+3") {
        println!("Parsed successfully!");
        println!("left = {}", expr.left);
        println!("right = {}", expr.right);
    } else {
        println!("Invalid expression");
    }
}
