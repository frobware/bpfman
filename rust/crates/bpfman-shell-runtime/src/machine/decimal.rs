use bpfman_shell_ir::BinaryOperator as Op;
use bpfman_shell_syntax::decimal_parts;
use num_bigint::{BigInt, Sign};

use super::{Number, Value};

pub(super) fn arithmetic(op: Op, left: Value, right: Value) -> Result<Value, String> {
    use Op::{Add, Divide, Multiply, Remainder, Subtract};

    let (a, left_exponent) =
        operand(left).ok_or_else(|| format!("arithmetic {op}: left operand is not numeric"))?;
    let (b, right_exponent) =
        operand(right).ok_or_else(|| format!("arithmetic {op}: right operand is not numeric"))?;
    if matches!(op, Divide | Remainder) && b == BigInt::ZERO {
        return Err("division by zero".to_owned());
    }

    let (coefficient, exponent) = match op {
        Multiply => (a * b, left_exponent + right_exponent),
        Divide => divide(a, b, left_exponent - right_exponent)?,
        Add | Subtract | Remainder => {
            let exponent = left_exponent.min(right_exponent);
            let a = a * power_of_ten(left_exponent.abs_diff(exponent));
            let b = b * power_of_ten(right_exponent.abs_diff(exponent));
            let coefficient = match op {
                Add => a + b,
                Subtract => a - b,
                _ => a % b,
            };
            (coefficient, exponent)
        }
        _ => return Err("expected arithmetic operator".to_owned()),
    };
    result(coefficient, exponent).map(Value::Number)
}

fn operand(value: Value) -> Option<(BigInt, i32)> {
    let Value::Number(number) = value else {
        return None;
    };
    let (coefficient, exponent) = decimal_parts(number.as_str())?;
    Some((coefficient.parse().ok()?, exponent))
}

fn power_of_ten(exponent: u32) -> BigInt {
    BigInt::from(10).pow(exponent)
}

fn divide(a: BigInt, b: BigInt, exponent: i32) -> Result<(BigInt, i32), String> {
    let (mut left, mut right) = (a.magnitude().clone(), b.magnitude().clone());
    while right != 0u32.into() {
        let remainder = &left % &right;
        (left, right) = (right, remainder);
    }
    let divisor = BigInt::from(left);
    let sign = if b.sign() == Sign::Minus { -1 } else { 1 };
    let mut numerator = a / &divisor * sign;
    let mut denominator = b.magnitude() / divisor.magnitude();
    // A reduced quotient terminates exactly if its denominator divides a power of ten.
    let mut twos = 0;
    let mut fives = 0;
    while &denominator % 2u32 == 0u32.into() {
        denominator /= 2u32;
        twos += 1;
    }
    while &denominator % 5u32 == 0u32.into() {
        denominator /= 5u32;
        fives += 1;
    }
    if denominator != 1u32.into() {
        return Err("division has no exact finite decimal result".to_owned());
    }
    let places = twos.max(fives);
    numerator *= BigInt::from(2).pow(places - twos) * BigInt::from(5).pow(places - fives);
    let places =
        i32::try_from(places).map_err(|_| "numeric result exceeds the representable range")?;
    Ok((numerator, exponent - places))
}

fn result(coefficient: BigInt, exponent: i32) -> Result<Number, String> {
    let signed = coefficient.to_string();
    let digits = signed.trim_start_matches('-');
    let significant = digits.trim_end_matches('0');
    let text = if significant.is_empty() {
        "0".to_owned()
    } else {
        let trailing = i32::try_from(digits.len() - significant.len())
            .map_err(|_| "numeric result exceeds the representable range")?;
        let sign = if coefficient.sign() == Sign::Minus {
            "-"
        } else {
            ""
        };
        format!("{sign}{significant}e{}", exponent + trailing)
    };
    Number::new(text).ok_or_else(|| "numeric result exceeds the representable range".to_owned())
}
