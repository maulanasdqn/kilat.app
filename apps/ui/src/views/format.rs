const BYTES_PER_UNIT: f64 = 1024.0;
const BYTE_UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
const MILLIS_PER_SECOND: f64 = 1000.0;
const SHOWN_TIME_CHARS: usize = 16;
const READ_LIMIT: i64 = 250;
const ZERO_DECIMAL_CURRENCIES: [&str; 6] = ["IDR", "JPY", "KRW", "VND", "CLP", "ISK"];
const CENTS_PER_UNIT: i64 = 100;

pub fn format_count(count: i64) -> String {
    let digits = count.unsigned_abs().to_string();
    let mut grouped = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    if count < 0 {
        return format!("-{grouped}");
    }
    grouped
}

const DAYS_PER_YEAR: i64 = 365;
const DAYS_PER_MONTH: i64 = 30;

pub fn format_age_words(days: i64) -> String {
    match (days / DAYS_PER_YEAR, days / DAYS_PER_MONTH) {
        (0, 0) => format_noun_count(days.max(0), "day"),
        (0, months) => format_noun_count(months, "month"),
        (years, _) => format_noun_count(years, "year"),
    }
}

pub fn format_noun_count(count: i64, noun: &str) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{} {noun}{suffix}", format_count(count))
}

pub fn format_change(change: i64) -> String {
    if change > 0 {
        return format!("+{}", format_count(change));
    }
    format_count(change)
}

pub fn format_price(price: Option<i64>, currency: &str) -> String {
    match price {
        Some(amount) if currency == "IDR" => format!("Rp{}", format_count(amount)),
        Some(amount) if ZERO_DECIMAL_CURRENCIES.contains(&currency) => {
            format!("{}\u{a0}{currency}", format_count(amount))
        }
        Some(amount) => format_cents(amount, currency),
        None => "-".to_string(),
    }
}

fn format_cents(amount: i64, currency: &str) -> String {
    let whole = format_count(amount / CENTS_PER_UNIT);
    let cents = (amount % CENTS_PER_UNIT).unsigned_abs();
    match find_currency_sign(currency) {
        Some(sign) => format!("{sign}{whole}.{cents:02}"),
        None => format!("{whole}.{cents:02}\u{a0}{currency}"),
    }
}

fn find_currency_sign(currency: &str) -> Option<&'static str> {
    match currency {
        "USD" => Some("$"),
        "EUR" => Some("€"),
        "GBP" => Some("£"),
        _ => None,
    }
}

pub fn format_optional_count(count: Option<i64>) -> String {
    count.map_or_else(|| "-".to_string(), format_count)
}

pub fn format_bytes(bytes: i64) -> String {
    let mut size = bytes.max(0) as f64;
    let mut unit = 0;
    while size >= BYTES_PER_UNIT && unit < BYTE_UNITS.len() - 1 {
        size /= BYTES_PER_UNIT;
        unit += 1;
    }
    format!("{size:.1} {}", BYTE_UNITS[unit])
}

pub fn format_seconds(millis: i64) -> String {
    format!("{:.1} s", millis as f64 / MILLIS_PER_SECOND)
}

pub fn format_lower_start(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().collect::<String>() + letters.as_str()
    })
}

pub fn format_time(timestamp: &str) -> String {
    timestamp
        .chars()
        .take(SHOWN_TIME_CHARS)
        .collect::<String>()
        .replace('T', " ")
}

pub fn format_limit_count(count: i64) -> String {
    if count >= READ_LIMIT {
        return format!("{READ_LIMIT} or more");
    }
    format_count(count)
}

pub fn format_source(source: &str) -> &'static str {
    match source {
        "tokopedia" => "Tokopedia",
        "lazada" => "Lazada",
        "shopee" => "Shopee",
        "meta_ads" => "Meta",
        "google_ads" => "Google",
        "tiktok" => "TikTok",
        "csv" => "CSV",
        "shopify" => "Shopify",
        _ => "Other",
    }
}

#[cfg(test)]
#[path = "format_tests.rs"]
mod tests;
