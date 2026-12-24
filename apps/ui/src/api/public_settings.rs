use dioxus::prelude::*;
use serde::Deserialize;
use serde::Serialize;

const DEFAULT_SITE_URL: &str = "https://kilat.app";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicSettings {
    pub is_writer_open: bool,
    pub site_url: String,
}

pub fn use_public_settings() -> PublicSettings {
    use_server_cached(read_settings)
}

fn read_settings() -> PublicSettings {
    let read = |name: &str| std::env::var(name).ok();
    PublicSettings {
        is_writer_open: read("POST_WRITER_OPEN").as_deref() == Some("true"),
        site_url: read("SITE_URL").unwrap_or_else(|| DEFAULT_SITE_URL.to_string()),
    }
}
