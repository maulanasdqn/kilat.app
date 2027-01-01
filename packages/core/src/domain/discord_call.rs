use chrono::{DateTime, Utc};
use serde_json::Value;

use super::discord::RequestDraft;

const PING: u64 = 1;
const COMMAND: u64 = 2;
const MESSAGE_COMMAND: u64 = 3;
const MAX_TEXT: usize = 4_000;
const MAX_NAME: usize = 100;
const LINK_START: &str = "https://discord.com/channels";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscordCall {
    Ping,
    Message(Box<PickedMessage>),
    Private,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedMessage {
    pub user_id: String,
    pub draft: RequestDraft,
}

pub fn read_discord_id(value: &Value) -> Option<&str> {
    let id = value.as_str()?;
    let is_id = (1..=20).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_digit());
    is_id.then_some(id)
}

fn read_name(value: &Value) -> Option<String> {
    let name: String = value.as_str()?.trim().chars().take(MAX_NAME).collect();
    (!name.is_empty()).then_some(name)
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn find_mark_words(mark: &str) -> Option<String> {
    if let Some(rest) = mark.strip_prefix("@&") {
        return is_digits(rest).then(|| "@role".to_string());
    }
    if let Some(rest) = mark.strip_prefix('@') {
        let id = rest.strip_prefix('!').unwrap_or(rest);
        return is_digits(id).then(|| "@person".to_string());
    }
    if let Some(rest) = mark.strip_prefix('#') {
        return is_digits(rest).then(|| "#channel".to_string());
    }
    let (name, id) = mark
        .strip_prefix("a:")
        .or(mark.strip_prefix(':'))?
        .split_once(':')?;
    is_digits(id).then(|| format!(":{name}:"))
}

pub fn hide_marks(text: &str) -> String {
    let (mut words, mut rest) = (String::new(), text);
    while let Some(start) = rest.find('<') {
        let (before, mark) = rest.split_at(start);
        words.push_str(before);
        let found = mark.find('>').and_then(|end| {
            let shown = find_mark_words(&mark[1..end])?;
            Some((shown, &mark[end + 1..]))
        });
        let (shown, next) = found.unwrap_or_else(|| ("<".to_string(), &mark[1..]));
        words.push_str(&shown);
        rest = next;
    }
    words.push_str(rest);
    words
}

fn read_message(call: &Value) -> Option<PickedMessage> {
    let command = &call["data"];
    let id = read_discord_id(&command["target_id"])?;
    let message = &command["resolved"]["messages"][id];
    let guild = read_discord_id(&call["guild_id"])?;
    let channel = read_discord_id(&message["channel_id"]);
    let channel = channel.or_else(|| read_discord_id(&call["channel_id"]))?;
    let written_at = message["timestamp"].as_str()?;
    let written_at = DateTime::parse_from_rfc3339(written_at).ok()?;
    let text = hide_marks(message["content"].as_str().unwrap_or_default());
    Some(PickedMessage {
        user_id: read_discord_id(&call["member"]["user"]["id"])?.to_string(),
        draft: RequestDraft {
            text: text.trim().chars().take(MAX_TEXT).collect(),
            link: format!("{LINK_START}/{guild}/{channel}/{id}"),
            server: read_name(&call["guild"]["name"]),
            channel: read_name(&call["channel"]["name"]),
            written_at: written_at.with_timezone(&Utc),
        },
    })
}

pub fn read_discord_call(call: &Value) -> DiscordCall {
    let kind = call["type"].as_u64();
    if kind == Some(PING) {
        return DiscordCall::Ping;
    }
    let is_message = call["data"]["type"].as_u64() == Some(MESSAGE_COMMAND);
    if kind != Some(COMMAND) || !is_message {
        return DiscordCall::Other;
    }
    if call["guild_id"].is_null() {
        return DiscordCall::Private;
    }
    read_message(call).map_or(DiscordCall::Other, |message| {
        DiscordCall::Message(Box::new(message))
    })
}

#[cfg(test)]
#[path = "discord_call_tests.rs"]
mod tests;
