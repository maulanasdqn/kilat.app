use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

const BROWSERS: [(&str, &str); 8] = [
    ("Edg", "Edge"),
    ("OPR/", "Opera"),
    ("SamsungBrowser/", "Samsung Internet"),
    ("Firefox/", "Firefox"),
    ("FxiOS/", "Firefox"),
    ("CriOS/", "Chrome"),
    ("Chrome/", "Chrome"),
    ("Version/", "Safari"),
];
const SYSTEMS: [(&str, &str); 7] = [
    ("iPhone", "iPhone"),
    ("iPad", "iPad"),
    ("Android", "Android"),
    ("Windows", "Windows"),
    ("CrOS", "Chromebook"),
    ("Macintosh", "Mac"),
    ("Linux", "Linux"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Device {
    pub id: Uuid,
    #[serde(default)]
    pub name: Option<String>,
    pub is_this: bool,
    pub seen_at: DateTime<Utc>,
}

#[async_trait]
pub trait DeviceRepository: Send + Sync {
    async fn save_device(&self, session: &str, name: &str) -> Result<()>;
    async fn list_devices(&self, session: &str) -> Result<Vec<Device>>;
    async fn delete_device(&self, session: &str, id: Uuid) -> Result<()>;
    async fn delete_other_devices(&self, session: &str) -> Result<()>;
}

fn find_word(browser: &str, words: &[(&str, &'static str)]) -> Option<&'static str> {
    let found = words.iter().find(|(sign, _)| browser.contains(sign));
    found.map(|(_, name)| *name)
}

pub fn format_device_name(browser: &str) -> Option<String> {
    let system = find_word(browser, &SYSTEMS)?;
    let name = find_word(browser, &BROWSERS);
    Some(name.map_or_else(|| system.to_string(), |name| format!("{system}, {name}")))
}

#[cfg(test)]
#[path = "device_tests.rs"]
mod tests;
