const BYTES_PER_UNIT: f64 = 1024.0;
const BYTE_UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
const MILLIS_PER_SECOND: f64 = 1000.0;
const SHOWN_TIME_CHARS: usize = 16;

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

pub fn format_price(price: Option<i64>, currency: &str) -> String {
    match price {
        Some(amount) if currency == "IDR" => format!("Rp{}", format_count(amount)),
        Some(amount) => format!("{} {currency}", format_count(amount)),
        None => "-".to_string(),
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

pub fn format_time(timestamp: &str) -> String {
    timestamp
        .chars()
        .take(SHOWN_TIME_CHARS)
        .collect::<String>()
        .replace('T', " ")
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
        _ => "Other",
    }
}
