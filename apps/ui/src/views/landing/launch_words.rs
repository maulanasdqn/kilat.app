use crate::api::launch_calls::LaunchSource;
use crate::views::account::attempt::Problem;

pub const LAUNCH_LINE: &str = "One email, on the day it opens. Then we delete your address.";
const MISSING_SOURCE: &str = "No source";

pub fn validate_launch_email(text: &str) -> Result<String, Problem> {
    let email = text.trim();
    let parts = email.split_once('@');
    let is_email = parts.is_some_and(|(name, host)| {
        !name.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
    });
    if is_email && !email.contains(char::is_whitespace) {
        return Ok(email.to_string());
    }
    Err(Problem::build("Write it like name@example.com", ""))
}

pub fn format_launch_done(email: &str) -> String {
    format!("You get one email at {email} on the day it opens")
}

pub fn format_launch_total(sources: &[LaunchSource]) -> String {
    match sources.iter().map(|row| row.count).sum::<i64>() {
        0 => "Nobody left an email yet".to_string(),
        1 => "1 person left an email".to_string(),
        count => format!("{count} people left an email"),
    }
}

pub fn format_launch_source(row: &LaunchSource) -> String {
    let source = row.source.as_deref().unwrap_or(MISSING_SOURCE);
    format!("{source}: {}", row.count)
}

#[cfg(test)]
#[path = "launch_words_tests.rs"]
mod tests;
