use crate::domain::error::DomainError;
use crate::domain::port::Result;

#[derive(Debug, Clone)]
pub struct SurrealConfig {
    pub url: String,
    pub namespace: String,
    pub database: String,
    pub username: String,
    pub password: String,
}

impl SurrealConfig {
    pub fn from_env() -> Result<Self> {
        let read = |key: &str, default: Option<&str>| {
            std::env::var(key)
                .ok()
                .filter(|value| !value.is_empty())
                .or_else(|| default.map(str::to_string))
                .ok_or_else(|| {
                    DomainError::InvalidInput(format!("Set the {key} environment variable."))
                })
        };
        Ok(Self {
            url: read("SURREAL_URL", None)?,
            namespace: read("SURREAL_NS", Some("kilat"))?,
            database: read("SURREAL_DB", Some("main"))?,
            username: read("SURREAL_USER", Some("root"))?,
            password: read("SURREAL_PASS", None)?,
        })
    }
}
