use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use serde_json::Value;

const SCRIPT_KEY: &str = "script";
const API_PREFIX: &str = "api:";

pub fn read_script_items(extracted: &Value) -> Result<Vec<Value>> {
    let script = extracted
        .get(SCRIPT_KEY)
        .ok_or_else(|| build_missing_error("page script result"))?;
    match read_nested_json(script) {
        Value::Array(items) => Ok(items),
        _ => Err(build_missing_error("list in the page script result")),
    }
}

pub fn read_script_value(extracted: &Value) -> Result<Value> {
    let script = extracted
        .get(SCRIPT_KEY)
        .ok_or_else(|| build_missing_error("page script result"))?;
    Ok(read_nested_json(script))
}

pub fn find_api_value(extracted: &Value, url_part: &str) -> Result<Value> {
    extracted
        .as_object()
        .and_then(|entries| {
            entries
                .iter()
                .find(|(key, _)| key.starts_with(API_PREFIX) && key.contains(url_part))
        })
        .map(|(_, value)| read_nested_json(value))
        .ok_or_else(|| build_missing_error(&format!("captured {url_part} response")))
}

pub fn read_text(item: &Value, pointer: &str) -> Option<String> {
    let text = item.pointer(pointer)?.as_str()?.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.to_string())
}

pub fn is_web_url(text: &str) -> bool {
    text.starts_with("https://") || text.starts_with("http://")
}

fn read_nested_json(value: &Value) -> Value {
    match value {
        Value::String(text) => serde_json::from_str(text).unwrap_or(Value::Null),
        other => other.clone(),
    }
}

fn build_missing_error(part: &str) -> DomainError {
    DomainError::Upstream(format!(
        "The browser result has no {part}. The site changed its layout or blocked the page. Look at the job result and update the collector."
    ))
}
