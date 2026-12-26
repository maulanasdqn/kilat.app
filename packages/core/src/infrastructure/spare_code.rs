use rand::Rng;
use uuid::Uuid;

use super::secret_token::build_token_hash;

pub const SPARE_CODES: usize = 8;
const LETTERS: &[u8; 31] = b"abcdefghjkmnpqrstuvwxyz23456789";
const PART_LENGTH: usize = 4;

fn build_part() -> String {
    let mut random = rand::rng();
    (0..PART_LENGTH)
        .map(|_| char::from(LETTERS[random.random_range(0..LETTERS.len())]))
        .collect()
}

pub fn build_spare_codes() -> Vec<String> {
    (0..SPARE_CODES)
        .map(|_| format!("{}-{}", build_part(), build_part()))
        .collect()
}

pub fn build_spare_hash(person_id: Uuid, code: &str) -> String {
    let letters: String = code.chars().filter(char::is_ascii_alphanumeric).collect();
    build_token_hash(&format!("{person_id}:{}", letters.to_ascii_lowercase()))
}

#[cfg(test)]
#[path = "spare_code_tests.rs"]
mod tests;
