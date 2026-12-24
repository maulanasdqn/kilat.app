use anyhow::{Context, Result};

use crate::get_env_or;

pub struct WorkerSettings {
    pub proxy_api_url: String,
    pub proxy_host: String,
    pub proxy_port: u16,
    pub proxy_pass: String,
    pub browser_url: String,
    pub browser_api_key: Option<String>,
    pub concurrency: usize,
    pub cache_ttl: u64,
    pub domain_max_rpm: u32,
}

fn get_required_env(key: &str) -> Result<String> {
    std::env::var(key).with_context(|| format!("{key} must be set"))
}

impl WorkerSettings {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            proxy_api_url: get_env_or("PROXY_API_URL", "http://localhost:3001"),
            proxy_host: get_env_or("PROXY_HOST", "localhost"),
            proxy_port: get_env_or("PROXY_PORT", "1080").parse()?,
            proxy_pass: get_required_env("PROXY_PASS")?,
            browser_url: get_env_or("BROWSER_URL", "http://localhost:3000"),
            browser_api_key: std::env::var("BROWSER_API_KEY").ok(),
            concurrency: get_env_or("WORKER_CONCURRENCY", "4").parse()?,
            cache_ttl: get_env_or("CACHE_TTL_SECS", "300").parse()?,
            domain_max_rpm: get_env_or("DOMAIN_MAX_RPM", "30").parse()?,
        })
    }
}
