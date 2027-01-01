use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_api::http::discord::DiscordSetup;
use kilat_core::adapter::discord::{DiscordConfig, DiscordSite};
use kilat_core::domain::discord::DiscordRepository;
use kilat_core::infrastructure::signature_key::SignatureKey;

use crate::get_env_or;

const PAGE_URL: &str = "https://discord.com/oauth2/authorize";
const API_URL: &str = "https://discord.com/api/v10";
const BACK_PATH: &str = "/discord/connected";

pub fn build_discord(
    requests: Arc<dyn DiscordRepository>,
    site_url: &str,
) -> Result<Option<DiscordSetup>> {
    let app_id = get_env_or("DISCORD_APP_ID", "");
    let secret = get_env_or("DISCORD_CLIENT_SECRET", "");
    let key = get_env_or("DISCORD_PUBLIC_KEY", "");
    if app_id.is_empty() || secret.is_empty() || key.is_empty() {
        return Ok(None);
    }
    let login = DiscordSite::build(DiscordConfig {
        app_id,
        secret,
        page_url: get_env_or("DISCORD_PAGE_URL", PAGE_URL),
        api_url: get_env_or("DISCORD_API_URL", API_URL),
        back_url: format!("{}{BACK_PATH}", site_url.trim_end_matches('/')),
    })?;
    Ok(Some(DiscordSetup {
        requests,
        login: Arc::new(login),
        key: SignatureKey::parse(&key).context("DISCORD_PUBLIC_KEY must have 64 hex characters")?,
    }))
}
