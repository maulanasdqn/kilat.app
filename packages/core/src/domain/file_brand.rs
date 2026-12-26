use serde::{Deserialize, Serialize};

use super::brand_profile::BrandDetails;

const HEX: u32 = 16;
const COLOR_LETTERS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileBrand {
    pub name: String,
    pub address: Option<String>,
    pub color: Option<[u8; 3]>,
}

fn build_short_address(website: &str) -> Option<String> {
    let address = website.trim();
    let address = address.split_once("://").map_or(address, |(_, rest)| rest);
    let address = address.strip_prefix("www.").unwrap_or(address);
    let host = address.split(['/', '?', '#']).next()?.trim();
    (!host.is_empty()).then(|| host.to_string())
}

pub fn parse_color(text: &str) -> Option<[u8; 3]> {
    let code = text.trim().strip_prefix('#')?;
    let code: String = if code.len() == COLOR_LETTERS / 2 {
        code.chars().flat_map(|letter| [letter, letter]).collect()
    } else {
        code.to_string()
    };
    if code.len() != COLOR_LETTERS || !code.is_ascii() {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(&code, HEX).ok()?.to_be_bytes();
    Some([red, green, blue])
}

impl FileBrand {
    pub fn build(details: &BrandDetails) -> Option<Self> {
        let name = details.name.trim();
        if name.is_empty() {
            return None;
        }
        Some(Self {
            name: name.to_string(),
            address: details.website.as_deref().and_then(build_short_address),
            color: details.colors.iter().find_map(|color| parse_color(color)),
        })
    }
}

#[cfg(test)]
#[path = "file_brand_tests.rs"]
mod tests;
