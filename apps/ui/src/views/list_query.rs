use std::fmt;

use crate::views::paged_list::encode_query_value;

const VIEW_KEY: &str = "view";
const SEARCH_KEY: &str = "q";
const PAGE_KEY: &str = "page";
const EXTRA_KEYS: [&str; 10] = [
    "sort",
    "media",
    "launched_within_days",
    "niche",
    "brand",
    "min_days",
    "currency",
    "product",
    "country",
    "sells",
];
const ROUTER_CODES: [(&str, &str); 3] = [("%25", "%2525"), ("%26", "%2526"), ("%2B", "%252B")];
const FIRST_PAGE: i64 = 1;
const HEX_BASE: u32 = 16;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListQuery {
    pub view: String,
    pub search: String,
    pub page: Option<i64>,
    pub extra: String,
}

pub fn decode_query_value(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let code = rest
            .get(1..3)
            .filter(|_| first == '%')
            .and_then(|digits| u8::from_str_radix(digits, HEX_BASE).ok());
        let length = if code.is_some() { 3 } else { first.len_utf8() };
        match (code, first) {
            (Some(byte), _) => bytes.push(byte),
            (None, '+') => bytes.push(b' '),
            (None, _) => bytes.extend_from_slice(&rest.as_bytes()[..length]),
        }
        rest = &rest[length..];
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn encode_for_router(text: &str) -> String {
    let codes = ROUTER_CODES.iter();
    codes.fold(text.to_string(), |text, (code, safe_code)| {
        text.replace(code, safe_code)
    })
}

pub fn find_extra_value(extra: &str, key: &str) -> Option<String> {
    extra
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| decode_query_value(value))
}

impl From<&str> for ListQuery {
    fn from(text: &str) -> Self {
        let mut query = Self::default();
        let mut extra = Vec::new();
        for (key, raw) in text.split('&').filter_map(|pair| pair.split_once('=')) {
            let value = decode_query_value(raw);
            match key {
                VIEW_KEY => query.view = value,
                SEARCH_KEY => query.search = value,
                PAGE_KEY => query.page = value.parse().ok().filter(|page| *page > FIRST_PAGE),
                _ if EXTRA_KEYS.contains(&key) => {
                    extra.push(format!("{key}={}", encode_query_value(&value)));
                }
                _ => {}
            }
        }
        query.extra = extra.join("&");
        query
    }
}

impl fmt::Display for ListQuery {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        for (key, value) in [(VIEW_KEY, &self.view), (SEARCH_KEY, &self.search)] {
            if !value.is_empty() {
                parts.push(format!("{key}={}", encode_query_value(value)));
            }
        }
        if let Some(page) = self.page {
            parts.push(format!("{PAGE_KEY}={page}"));
        }
        if !self.extra.is_empty() {
            parts.push(self.extra.clone());
        }
        formatter.write_str(&encode_for_router(&parts.join("&")))
    }
}

#[cfg(test)]
#[path = "list_query_tests.rs"]
mod tests;
