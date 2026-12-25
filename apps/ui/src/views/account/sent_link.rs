use serde::Deserialize;
use serde::Serialize;

use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::browser_time::load_now_seconds;

const KEY: &str = "new-email";
const LINK_SECONDS: u32 = 24 * 60 * 60;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct SentLink {
    old: String,
    new: String,
    sent_at: u32,
}

fn is_open(link: &SentLink, (email, now): (&str, u32)) -> bool {
    link.old == email && now.saturating_sub(link.sent_at) < LINK_SECONDS
}

pub async fn save_sent_link(old: &str, new: &str) {
    let link = SentLink {
        old: old.to_string(),
        new: new.to_string(),
        sent_at: load_now_seconds().await,
    };
    save_words(KEY, &link);
}

pub async fn load_open_link(email: &str) -> Option<String> {
    let link = load_words::<SentLink>(KEY).await?;
    let now = load_now_seconds().await;
    is_open(&link, (email, now)).then_some(link.new)
}

#[cfg(test)]
#[path = "sent_link_tests.rs"]
mod tests;
