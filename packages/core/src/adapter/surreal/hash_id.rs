use std::fmt::Write;

use sha2::{Digest, Sha256};

pub(super) fn build_hash_id(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .fold(String::new(), |mut hash, byte| {
            let _ = write!(hash, "{byte:02x}");
            hash
        })
}
