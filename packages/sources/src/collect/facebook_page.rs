use kilat_core::domain::error::DomainError;
use kilat_core::domain::meta_page::is_page_id;
use kilat_core::domain::port::Result;
use reqwest::Url;
use serde_json::Value;

use super::page_value::{read_script_value, read_text};

pub const SCRIPT: &str = include_str!("scripts/facebook_page.js");
const FACEBOOK_URL: &str = "https://www.facebook.com/";

pub fn build_url(handle: &str) -> Result<String> {
    let url = format!("{FACEBOOK_URL}{}", handle.trim());
    Url::parse(&url).map(String::from).map_err(|err| {
        DomainError::InvalidInput(format!("The handle \"{handle}\" makes a bad URL: {err}."))
    })
}

pub fn read_page_id(extracted: &Value) -> Result<Option<String>> {
    let value = read_script_value(extracted)?;
    Ok(read_text(&value, "/page_id").filter(|id| is_page_id(id)))
}

#[cfg(test)]
#[path = "facebook_page_tests.rs"]
mod tests;
