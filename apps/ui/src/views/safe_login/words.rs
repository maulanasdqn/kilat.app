use crate::api::safe_login::Device;
use crate::api::safe_login::SecondStep;
use crate::views::dates::format_date;
use crate::views::dates::format_moment;
use crate::views::format::format_noun_count;

const ALL_CODES: i64 = 8;
const FEW_CODES: i64 = 2;
const PHONES: [&str; 2] = ["iPhone", "Android"];
const UNKNOWN: &str = "A device from before";

pub fn read_digits(text: &str) -> String {
    let digits = text.chars().filter(char::is_ascii_digit);
    digits.take(6).collect()
}

pub fn is_full(digits: &str) -> bool {
    digits.len() == 6
}

pub fn format_step_row(step: &SecondStep) -> String {
    if step.started_at.is_none() {
        return "Off. A code from your phone keeps others out".to_string();
    }
    match step.spare_codes {
        0 => "On. You have no backup codes left. Get new ones".to_string(),
        count if count <= FEW_CODES => {
            let codes = format_noun_count(count, "backup code");
            format!("On. Only {codes} left. Get new ones")
        }
        _ => "On. A new device needs a code from your phone".to_string(),
    }
}

pub fn format_step_start(step: &SecondStep) -> String {
    let rest = "A new device needs your password and a code from your phone";
    let day = step.started_at.as_deref().and_then(format_date);
    day.map_or_else(|| rest.to_string(), |day| format!("On since {day}. {rest}"))
}

pub fn format_codes_left(count: i64) -> String {
    format!("You have {count} of {ALL_CODES} left")
}

pub fn format_device_count(count: usize) -> String {
    match count {
        0 | 1 => "You are logged in only here".to_string(),
        count => format!("You are logged in on {count}"),
    }
}

pub fn format_device_name(device: &Device) -> String {
    device.name.clone().unwrap_or_else(|| UNKNOWN.to_string())
}

pub fn format_device_use(device: &Device) -> String {
    if device.is_this {
        let name = device.name.as_deref().unwrap_or_default();
        let is_phone = PHONES.iter().any(|phone| name.starts_with(phone));
        let kind = if is_phone { "phone" } else { "device" };
        return format!("This {kind}");
    }
    let moment = format_moment(&device.seen_at);
    moment.map_or_else(String::new, |moment| format!("Used {moment}"))
}

pub fn format_others(count: usize) -> String {
    if count == 1 {
        return "Log out the other one".to_string();
    }
    format!("Log out the {count} others")
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
