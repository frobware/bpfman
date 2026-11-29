/// Whether text is one supported shell number.
#[must_use]
pub fn is_json_number(text: &str) -> bool {
    decimal_parts(text).is_some()
}

/// The normalised signed coefficient and exponent of a supported JSON number.
#[must_use]
pub fn decimal_parts(text: &str) -> Option<(String, i32)> {
    if text.len() > 16384 {
        return None;
    }
    number_form(text)?;
    let (mantissa, exponent) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
    let exponent = exponent.parse::<i32>().ok()?;
    if !(-4096..=4096).contains(&exponent) {
        return None;
    }
    let unsigned = mantissa.strip_prefix('-').unwrap_or(mantissa);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let digits = format!("{whole}{fraction}");
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Some(("0".to_owned(), 0));
    }
    let coefficient = digits.trim_end_matches('0');
    let scale = i32::try_from(digits.len() - coefficient.len()).ok()?
        - i32::try_from(fraction.len()).ok()?;
    let exponent = exponent + scale;
    if coefficient.len() > 4096 || !(-4096..=4096).contains(&exponent) {
        return None;
    }
    let sign = if mantissa.starts_with('-') { "-" } else { "" };
    Some((format!("{sign}{coefficient}"), exponent))
}

/// Render a supported number in plain decimal notation.
#[must_use]
pub fn canonical_number(text: &str) -> Option<String> {
    let (coefficient, exponent) = decimal_parts(text)?;
    let places = usize::try_from(exponent.unsigned_abs()).ok()?;
    if exponent >= 0 {
        return Some(coefficient + &"0".repeat(places));
    }
    let (sign, digits) = coefficient
        .strip_prefix('-')
        .map_or(("", coefficient.as_str()), |digits| ("-", digits));
    if places < digits.len() {
        let (whole, fraction) = digits.split_at(digits.len() - places);
        Some(format!("{sign}{whole}.{fraction}"))
    } else {
        Some(format!(
            "{sign}0.{}{digits}",
            "0".repeat(places - digits.len())
        ))
    }
}

pub(super) fn number_form(text: &str) -> Option<bool> {
    let bytes = text.as_bytes();
    let mut i = usize::from(bytes.first() == Some(&b'-'));
    match bytes.get(i) {
        Some(b'0') => i += 1,
        Some(b'1'..=b'9') => {
            i += 1;
            while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
        }
        _ => return None,
    }
    let mut fractional = false;
    if bytes.get(i) == Some(&b'.') {
        fractional = true;
        i += 1;
        let begin = i;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == begin {
            return None;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        fractional = true;
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let begin = i;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == begin {
            return None;
        }
    }
    (i == bytes.len()).then_some(fractional)
}
