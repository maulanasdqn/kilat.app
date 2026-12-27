use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

pub const WORDS_NAME: &str = "words.txt";
pub const VIDEO_NAME: &str = "video";
pub const WORK_DAYS: i64 = 90;
const WORK_PREFIX: &str = "work/";
const MAX_NAME: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkSource {
    Text(String),
    Media {
        key: String,
        #[serde(default)]
        size: Option<u64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkEntry {
    pub name: String,
    pub source: WorkSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkCopy {
    pub ends_at: DateTime<Utc>,
    pub entries: Vec<WorkEntry>,
}

impl WorkEntry {
    pub fn get_size(&self) -> Option<u64> {
        match &self.source {
            WorkSource::Text(text) => Some(text.len() as u64),
            WorkSource::Media { size, .. } => *size,
        }
    }

    pub fn find_day(&self) -> Option<NaiveDate> {
        let mut parts = self.name.split('/');
        parts.find_map(|part| part.split(' ').next()?.parse().ok())
    }

    pub fn is_video(&self) -> bool {
        self.name.rsplit('/').next() == Some(VIDEO_NAME)
    }
}

pub fn build_work_key(token_hash: &str) -> String {
    format!("{WORK_PREFIX}{token_hash}")
}

pub fn build_folder_name(day: NaiveDate, title: &str) -> String {
    let letters = title.chars().map(|letter| {
        let is_plain = letter.is_alphanumeric() || letter == '-';
        if is_plain {
            letter
        } else {
            ' '
        }
    });
    let text: String = letters.collect();
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = words.chars().take(MAX_NAME).collect();
    format!("{day} {}", short.trim()).trim().to_string()
}

pub fn build_new_name(name: &str, used: &mut BTreeSet<String>) -> String {
    let copies = (2..).map(|count: usize| format!("{name} {count}"));
    let mut names = std::iter::once(name.to_string()).chain(copies);
    let found = names.find(|name| !used.contains(&name.to_lowercase()));
    let found = found.unwrap_or_default();
    used.insert(found.to_lowercase());
    found
}

#[cfg(test)]
#[path = "work_copy_tests.rs"]
mod tests;
