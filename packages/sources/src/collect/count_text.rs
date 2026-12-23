const THOUSAND: i64 = 1_000;
const MILLION: i64 = 1_000_000;
const DECIMAL_BASE: i64 = 10;

pub fn parse_sold_count(text: &str) -> Option<i64> {
    let lower = text.to_lowercase();
    let (number, rest) = split_first_number(&lower)?;
    let suffix = rest.trim_start_matches(['+', ' ']);
    match find_multiplier(suffix) {
        Some(multiplier) => parse_scaled(number, multiplier),
        None => parse_whole(number),
    }
}

pub fn parse_rupiah(text: &str) -> Option<i64> {
    let (number, _) = split_first_number(text)?;
    parse_whole(number)
}

pub fn parse_minor_units(text: &str, decimals: u32) -> Option<i64> {
    let (whole, fraction) = text.trim().split_once('.').unwrap_or((text.trim(), ""));
    let width = usize::try_from(decimals).ok()?;
    let padded: String = fraction
        .chars()
        .chain(std::iter::repeat('0'))
        .take(width)
        .collect();
    let digits = format!("{whole}{padded}");
    if digits.is_empty() || !digits.chars().all(|letter| letter.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

pub fn parse_rating(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|rating| *rating > 0.0)
}

fn split_first_number(text: &str) -> Option<(&str, &str)> {
    let start = text.find(|letter: char| letter.is_ascii_digit())?;
    let tail = &text[start..];
    let length = tail
        .find(|letter: char| !(letter.is_ascii_digit() || letter == '.' || letter == ','))
        .unwrap_or(tail.len());
    let number = tail[..length].trim_end_matches(['.', ',']);
    Some((number, &tail[length..]))
}

fn find_multiplier(suffix: &str) -> Option<i64> {
    if suffix.starts_with("rb") || suffix.starts_with('k') {
        return Some(THOUSAND);
    }
    if suffix.starts_with("jt") || suffix.starts_with('m') {
        return Some(MILLION);
    }
    None
}

fn parse_whole(number: &str) -> Option<i64> {
    number.replace(['.', ','], "").parse().ok()
}

fn parse_scaled(number: &str, multiplier: i64) -> Option<i64> {
    let (whole, fraction) = number.split_once(['.', ',']).unwrap_or((number, ""));
    let whole_value: i64 = whole.parse().ok()?;
    if fraction.is_empty() {
        return whole_value.checked_mul(multiplier);
    }
    let fraction_value: i64 = fraction.parse().ok()?;
    let fraction_scale = DECIMAL_BASE.checked_pow(u32::try_from(fraction.len()).ok()?)?;
    let scaled_fraction = fraction_value.checked_mul(multiplier)? / fraction_scale;
    whole_value
        .checked_mul(multiplier)?
        .checked_add(scaled_fraction)
}
