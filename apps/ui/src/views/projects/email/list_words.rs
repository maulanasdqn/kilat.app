use crate::api::card_emails::EmailRow;
use crate::views::projects::email::email_words::get_turn_name;
use crate::views::projects::words::format_value;

const SHOWN_NAMES: usize = 2;

pub fn format_list_title(count: usize) -> String {
    match count {
        0 => "No email waits for you".to_string(),
        1 => "1 email waits for you".to_string(),
        count => format!("{count} emails wait for you"),
    }
}

pub fn format_quiet(days: i64) -> String {
    match days {
        ..1 => "no answer since today".to_string(),
        1 => "no answer for 1 day".to_string(),
        days => format!("no answer for {days} days"),
    }
}

pub fn format_row_detail(row: &EmailRow, currency: &str) -> String {
    let name = get_turn_name(row.turn);
    let quiet = row.quiet_days.map(format_quiet);
    let value = row.value.map(|value| format_value(value, currency));
    match quiet.or(value) {
        Some(detail) => format!("{name} email, {detail}"),
        None => format!("{name} email"),
    }
}

pub fn format_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        _ => {
            let shown = names[..SHOWN_NAMES].join(", ");
            format!("{shown} and {} more", names.len() - SHOWN_NAMES)
        }
    }
}

#[cfg(test)]
#[path = "list_words_tests.rs"]
mod tests;
