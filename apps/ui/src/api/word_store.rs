use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde::Serialize;

use crate::api::post_types::PostRequest;

const START: &str = "const start = 'kilat-words:'; const owner = 'kilat-words-owner'; \
    const deleteAll = () => Object.keys(localStorage) \
        .filter((key) => key.startsWith(start)).forEach((key) => localStorage.removeItem(key));";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredDraft {
    pub request: PostRequest,
    pub post_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredWish {
    pub text: String,
    pub is_sent: bool,
}

pub fn build_draft_key(ad_id: Option<&str>) -> String {
    ad_id.map_or_else(|| "create".to_string(), |id| format!("ad:{id}"))
}

pub fn build_post_key(id: &str) -> String {
    format!("post:{id}")
}

pub fn build_wish_key(id: &str) -> String {
    format!("wish:{id}")
}

fn build_owner(email: &str) -> String {
    let mut hasher = DefaultHasher::new();
    email.trim().to_lowercase().hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

fn start_script(work: &str) {
    let _ = document::eval(&format!("try {{ {START} {work} }} catch {{}}"));
}

fn format_quoted(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

pub fn save_words(key: &str, words: &impl Serialize) {
    let key = format_quoted(&key);
    let text = format_quoted(&format_quoted(words));
    start_script(&format!("localStorage.setItem(start + {key}, {text});"));
}

pub fn delete_words(key: &str) {
    let key = format_quoted(&key);
    start_script(&format!("localStorage.removeItem(start + {key});"));
}

pub async fn load_words<T: DeserializeOwned>(key: &str) -> Option<T> {
    let key = format_quoted(&key);
    let script = format!(
        "try {{ {START} return localStorage.getItem(start + {key}) || ''; }} catch {{ return ''; }}"
    );
    let text = document::eval(&script).join::<String>().await.ok()?;
    serde_json::from_str(&text).ok()
}

pub fn delete_all_words() {
    start_script("deleteAll();");
}

pub fn set_word_owner(email: &str) {
    let name = build_owner(email);
    start_script(&format!(
        "if (localStorage.getItem(owner) !== '{name}') {{ deleteAll(); \
        localStorage.setItem(owner, '{name}'); }}"
    ));
}

#[cfg(test)]
#[path = "word_store_tests.rs"]
mod tests;
