use crate::views::dates::format_recent_day;
use crate::views::format::format_noun_count;

pub fn format_back_reason(sold_days: i64, back_at: &str) -> String {
    let sold = format!("Sold out for {}", format_noun_count(sold_days, "day"));
    let day = format_recent_day(back_at);
    match day
        .as_deref()
        .map(|day| day.strip_prefix("on ").unwrap_or(day))
    {
        Some("today") => format!("{sold}, back today"),
        Some(day) => format!("{sold}, back since {day}"),
        None => format!("{sold}, back now"),
    }
}

#[cfg(test)]
#[path = "back_words_tests.rs"]
mod tests;
