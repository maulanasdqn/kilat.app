use crate::api::discord_calls::DiscordRequest;
use crate::views::dates::format_days_ago;
use crate::views::format::format_noun_count;
use crate::views::waiting::format_minutes_ago;

const UNKNOWN_SERVER: &str = "A Discord server";

pub fn get_server_name(request: &DiscordRequest) -> &str {
    request.server.as_deref().unwrap_or(UNKNOWN_SERVER)
}

pub fn format_place(request: &DiscordRequest) -> String {
    let time = format_minutes_ago(request.minutes_ago);
    let time = time.or_else(|| format_days_ago(&request.written_at));
    match (&request.channel, time) {
        (Some(channel), Some(time)) => format!("# {channel}, {time}"),
        (Some(channel), None) => format!("# {channel}"),
        (None, time) => time.unwrap_or_default(),
    }
}

pub fn format_title(requests: &[DiscordRequest]) -> String {
    let is_open = |request: &&DiscordRequest| request.answered_at.is_none();
    match requests.iter().filter(is_open).count() {
        0 if requests.is_empty() => "No requests yet".to_string(),
        0 => "You answered all requests".to_string(),
        count => format!("{} to answer", format_noun_count(count as i64, "request")),
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
