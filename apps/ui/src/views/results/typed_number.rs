const THOUSAND: i64 = 1_000;
const MILLION: i64 = 1_000_000;
const GROUP: usize = 3;
const MOST_DIGITS: usize = 12;

pub const EXAMPLE: &str = "Write a number, such as 2,300 or 2.3K";

fn parse_digits(text: &str) -> Option<i64> {
    let is_number = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let is_short = text.len() <= MOST_DIGITS;
    (is_number && is_short).then(|| text.parse().ok()).flatten()
}

fn parse_groups(text: &str) -> Option<i64> {
    let parts: Vec<&str> = text.split([',', '.', ' ', '\u{a0}', '\u{202f}']).collect();
    let is_group = |part: &&str| part.len() == GROUP;
    if parts.len() > 1 && (parts[0].len() > GROUP || !parts[1..].iter().all(is_group)) {
        return None;
    }
    parse_digits(&parts.concat())
}

fn parse_short(text: &str, scale: i64) -> Option<i64> {
    let (whole, part) = text.split_once(['.', ',']).unwrap_or((text, "0"));
    if part.len() > GROUP {
        return None;
    }
    let size = 10_i64.pow(u32::try_from(part.len()).ok()?);
    let whole = parse_digits(whole)?.checked_mul(scale)?;
    whole.checked_add(parse_digits(part)? * scale / size)
}

pub fn parse_count(text: &str) -> Option<i64> {
    let text = text.trim().to_lowercase();
    let scale = match text.chars().last()? {
        'k' => THOUSAND,
        'm' => MILLION,
        _ => return parse_groups(&text),
    };
    parse_short(text[..text.len() - 1].trim_end(), scale)
}

pub fn parse_field(text: &str) -> Result<Option<i64>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let found = parse_count(text).map(Some);
    found.ok_or_else(|| EXAMPLE.to_string())
}

#[cfg(test)]
#[path = "typed_number_tests.rs"]
mod tests;
