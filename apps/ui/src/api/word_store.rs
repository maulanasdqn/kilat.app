use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde::Serialize;

use crate::api::post_types::PostRequest;

const START: &str = "const all = 'kilat-words:'; const owner = 'kilat-words-owner'; \
    const brand = localStorage.getItem('kilat-brand') || ''; \
    const start = brand ? all + brand + ':' : all; \
    const deleteAll = () => Object.keys(localStorage) \
        .filter((key) => key.startsWith(all)).forEach((key) => localStorage.removeItem(key));";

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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredAd {
    pub brand: String,
    pub words: String,
}

pub fn build_added_key(id: &str) -> String {
    format!("added:{id}")
}

pub fn build_draft_key(request: &PostRequest) -> String {
    if let Some(id) = &request.question_id {
        let kind = if request.is_article {
            "answer"
        } else {
            "question"
        };
        return format!("{kind}:{id}");
    }
    match (&request.like_id, &request.ad_id, request.opening) {
        (Some(id), _, _) => format!("like:{id}"),
        (None, Some(id), _) => format!("ad:{id}"),
        (None, None, Some(opening)) => format!("start:{}", opening.get_key()),
        (None, None, None) if request.angle.is_some() => "own".to_string(),
        (None, None, None) => "create".to_string(),
    }
}

pub fn build_post_key(id: &str) -> String {
    format!("post:{id}")
}

pub fn build_wish_key(id: &str) -> String {
    format!("wish:{id}")
}

pub fn build_answer_key(id: &str) -> String {
    format!("discord:{id}")
}

pub fn build_turn_key(id: &str, (place, day): (&str, &str)) -> String {
    format!("turn:{id}:{place}:{day}")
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

pub fn replace_word_owner(email: &str) {
    let name = build_owner(email);
    start_script(&format!(
        "if (localStorage.getItem(owner)) localStorage.setItem(owner, '{name}');"
    ));
}

pub fn save_word_brand(id: Option<&str>) {
    let id = format_quoted(&id.unwrap_or_default());
    start_script(&format!(
        "if (brand !== {id}) localStorage.setItem('kilat-brand', {id});"
    ));
}

pub async fn wait_for_new_brand() -> bool {
    let script = "const read = () => localStorage.getItem('kilat-brand') || ''; \
        return await new Promise((done) => { let brand = null; \
        try { brand = read(); } catch { return; } \
        window.addEventListener('storage', (event) => { \
            if (event.key === 'kilat-brand' && read() !== brand) done(true); }); });";
    document::eval(script).join::<bool>().await.unwrap_or(false)
}

#[cfg(test)]
#[path = "word_store_tests.rs"]
mod tests;
