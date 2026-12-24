use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use sha2::Sha256;

const MAX_AGE_SECS: i64 = 300;

fn build_mac((body, time): (&str, i64), secret: &str) -> Option<Hmac<Sha256>> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(format!("{time}.{body}").as_bytes());
    Some(mac)
}

fn read_hex(text: &str) -> Option<Vec<u8>> {
    let is_hex = text.len().is_multiple_of(2) && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    if !is_hex {
        return None;
    }
    let pairs = (0..text.len()).step_by(2);
    pairs
        .map(|start| u8::from_str_radix(&text[start..start + 2], 16).ok())
        .collect()
}

pub fn build_signature((body, time): (&str, i64), secret: &str) -> Option<String> {
    let mac = build_mac((body, time), secret)?;
    let code = mac.finalize().into_bytes();
    Some(format!("t={time},v1={code:x}"))
}

pub fn is_signed((body, header): (&str, &str), secret: &str, now: DateTime<Utc>) -> bool {
    let parts = || {
        header
            .split(',')
            .filter_map(|part| part.trim().split_once('='))
    };
    let times = parts().filter(|(key, _)| *key == "t");
    let time = times.filter_map(|(_, value)| value.parse::<i64>().ok());
    let Some(time) = time.into_iter().next() else {
        return false;
    };
    let Some(mac) = build_mac((body, time), secret) else {
        return false;
    };
    let codes = parts().filter(|(key, _)| *key == "v1");
    let mut codes = codes.filter_map(|(_, value)| read_hex(value));
    let is_new = now.timestamp().abs_diff(time) <= MAX_AGE_SECS.unsigned_abs();
    is_new && codes.any(|code| mac.clone().verify_slice(&code).is_ok())
}

#[cfg(test)]
#[path = "signature_tests.rs"]
mod tests;
