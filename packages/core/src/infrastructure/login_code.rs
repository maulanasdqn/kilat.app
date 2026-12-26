use chrono::{DateTime, Utc};
use rand::Rng;
use ring::hmac::{sign, Key, HMAC_SHA1_FOR_LEGACY_USE_ONLY};

const SECRET_BYTES: usize = 20;
const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const BITS: usize = 5;
const TURN_SECONDS: i64 = 30;
const NEAR_TURNS: [i64; 3] = [0, -1, 1];
const CODE_LIMIT: u32 = 1_000_000;

pub fn build_code_key() -> String {
    let bytes: [u8; SECRET_BYTES] = rand::rng().random();
    write_letters(&bytes)
}

fn write_letters(bytes: &[u8]) -> String {
    let bits: Vec<u8> = bytes
        .iter()
        .flat_map(|byte| (0..8).rev().map(move |place| (byte >> place) & 1))
        .collect();
    bits.chunks(BITS)
        .map(|part| {
            let number = part.iter().fold(0, |sum, bit| (sum << 1) | bit);
            let place = number << (BITS - part.len());
            char::from(LETTERS[usize::from(place)])
        })
        .collect()
}

fn read_letters(text: &str) -> Option<Vec<u8>> {
    let mut bits = Vec::with_capacity(text.len() * BITS);
    for letter in text.bytes() {
        let place = LETTERS.iter().position(|known| *known == letter)?;
        bits.extend(
            (0..BITS)
                .rev()
                .map(|turn| u8::from((place >> turn) & 1 == 1)),
        );
    }
    let bytes = bits.chunks_exact(8);
    Some(
        bytes
            .map(|part| part.iter().fold(0, |sum, bit| (sum << 1) | bit))
            .collect(),
    )
}

fn build_code(secret: &[u8], turn: i64) -> String {
    let key = Key::new(HMAC_SHA1_FOR_LEGACY_USE_ONLY, secret);
    let tag = sign(&key, &turn.to_be_bytes());
    let bytes = tag.as_ref();
    let start = usize::from(bytes[bytes.len() - 1] & 0x0f);
    let part = [
        bytes[start] & 0x7f,
        bytes[start + 1],
        bytes[start + 2],
        bytes[start + 3],
    ];
    format!("{:06}", u32::from_be_bytes(part) % CODE_LIMIT)
}

pub fn build_code_at(key: &str, now: DateTime<Utc>) -> Option<String> {
    let secret = read_letters(key)?;
    Some(build_code(&secret, now.timestamp() / TURN_SECONDS))
}

pub fn find_code_turn(key: &str, code: &str, now: DateTime<Utc>) -> Option<i64> {
    let secret = read_letters(key)?;
    let turn = now.timestamp() / TURN_SECONDS;
    NEAR_TURNS
        .into_iter()
        .map(|step| turn + step)
        .find(|near| build_code(&secret, *near) == code)
}

#[cfg(test)]
#[path = "login_code_tests.rs"]
mod tests;
