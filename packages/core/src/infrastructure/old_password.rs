use hmac::{Hmac, Mac};
use sha2::Sha256;
use unicode_normalization::UnicodeNormalization;

const LOG_ROUNDS: u8 = 14;
const BLOCK_SIZE: u32 = 16;
const LANES: u32 = 1;
const KEY_LENGTH: usize = 64;
const COMPARE_KEY: &[u8] = b"kilat old password";

fn read_hex(text: &str) -> Option<Vec<u8>> {
    let pairs = (0..text.len()).step_by(2);
    let bytes = pairs.map(|place| u8::from_str_radix(text.get(place..place + 2)?, 16).ok());
    bytes.collect()
}

fn is_same(left: &[u8], right: &[u8]) -> bool {
    let build = |bytes: &[u8]| {
        let mut mac = Hmac::<Sha256>::new_from_slice(COMPARE_KEY).ok()?;
        mac.update(bytes);
        Some(mac)
    };
    let (Some(left), Some(right)) = (build(left), build(right)) else {
        return false;
    };
    left.verify(&right.finalize().into_bytes()).is_ok()
}

pub fn split_old_hash(hash: &str) -> Option<(&str, Vec<u8>)> {
    let (salt, key) = hash.split_once(':')?;
    let key = read_hex(key)?;
    (!salt.is_empty() && key.len() == KEY_LENGTH).then_some((salt, key))
}

pub fn is_old_match(password: &str, (salt, key): (&str, &[u8])) -> bool {
    let password: String = password.nfkc().collect();
    let Ok(params) = scrypt::Params::new(LOG_ROUNDS, BLOCK_SIZE, LANES, KEY_LENGTH) else {
        return false;
    };
    let mut found = [0u8; KEY_LENGTH];
    let result = scrypt::scrypt(password.as_bytes(), salt.as_bytes(), &params, &mut found);
    result.is_ok() && is_same(&found, key)
}

#[cfg(test)]
#[path = "old_password_tests.rs"]
mod tests;
