use ring::signature::{UnparsedPublicKey, ED25519};

const KEY_BYTES: usize = 32;

pub struct SignatureKey(Vec<u8>);

fn read_hex(text: &str) -> Option<Vec<u8>> {
    let is_hex = text.bytes().all(|byte| byte.is_ascii_hexdigit());
    if !is_hex || !text.len().is_multiple_of(2) {
        return None;
    }
    let pairs = (0..text.len()).step_by(2);
    let read = |start: usize| u8::from_str_radix(&text[start..start + 2], 16).ok();
    pairs.map(read).collect()
}

impl SignatureKey {
    pub fn parse(key: &str) -> Option<Self> {
        let bytes = read_hex(key.trim())?;
        (bytes.len() == KEY_BYTES).then_some(Self(bytes))
    }

    pub fn is_match(&self, signature: &str, parts: (&str, &[u8])) -> bool {
        let Some(signature) = read_hex(signature) else {
            return false;
        };
        let signed = [parts.0.as_bytes(), parts.1].concat();
        let key = UnparsedPublicKey::new(&ED25519, &self.0);
        key.verify(&signed, &signature).is_ok()
    }
}

#[cfg(test)]
#[path = "signature_key_tests.rs"]
mod tests;
