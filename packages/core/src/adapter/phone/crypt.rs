use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use ring::agreement::{agree_ephemeral, EphemeralPrivateKey, UnparsedPublicKey, ECDH_P256};
use ring::hkdf::{KeyType, Prk, Salt, HKDF_SHA256};
use ring::rand::{SecureRandom, SystemRandom};

use crate::domain::phone::Phone;

const SALT_BYTES: usize = 16;
const RECORD_SIZE: u32 = 4_096;
const LAST_RECORD: u8 = 2;
const KEY_LABEL: &[u8] = b"Content-Encoding: aes128gcm\0";
const NONCE_LABEL: &[u8] = b"Content-Encoding: nonce\0";
const SHARED_LABEL: &[u8] = b"WebPush: info\0";

struct Length(usize);

impl KeyType for Length {
    fn len(&self) -> usize {
        self.0
    }
}

fn build_bytes<const SIZE: usize>(source: &Prk, label: &[&[u8]]) -> Option<[u8; SIZE]> {
    let mut bytes = [0; SIZE];
    let found = source.expand(label, Length(SIZE)).ok()?;
    found.fill(&mut bytes).ok()?;
    Some(bytes)
}

fn build_shared_secret(
    shared: &[u8],
    (secret, reader, writer): (&[u8], &[u8], &[u8]),
) -> Option<[u8; 32]> {
    let source = Salt::new(HKDF_SHA256, secret).extract(shared);
    build_bytes(&source, &[SHARED_LABEL, reader, writer])
}

fn close_record((secret, salt): (&[u8; 32], &[u8; SALT_BYTES]), text: &[u8]) -> Option<Vec<u8>> {
    let source = Salt::new(HKDF_SHA256, salt).extract(secret);
    let key: [u8; 16] = build_bytes(&source, &[KEY_LABEL])?;
    let nonce: [u8; 12] = build_bytes(&source, &[NONCE_LABEL])?;
    let key = LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &key).ok()?);
    let mut record = [text, &[LAST_RECORD]].concat();
    let nonce = Nonce::assume_unique_for_key(nonce);
    key.seal_in_place_append_tag(nonce, Aad::empty(), &mut record)
        .ok()?;
    Some(record)
}

pub fn close_text(phone: &Phone, text: &[u8]) -> Option<Vec<u8>> {
    let random = SystemRandom::new();
    let decode = |text: &str| URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok();
    let (reader, secret) = (decode(&phone.public_key)?, decode(&phone.secret)?);
    let mut salt = [0; SALT_BYTES];
    random.fill(&mut salt).ok()?;
    let own = EphemeralPrivateKey::generate(&ECDH_P256, &random).ok()?;
    let writer = own.compute_public_key().ok()?;
    let writer = writer.as_ref();
    let other = UnparsedPublicKey::new(&ECDH_P256, &reader);
    let secret = agree_ephemeral(own, &other, |shared| {
        build_shared_secret(shared, (&secret, &reader, writer))
    });
    let record = close_record((&secret.ok()??, &salt), text)?;
    let length = u8::try_from(writer.len()).ok()?;
    let head = [&salt[..], &RECORD_SIZE.to_be_bytes(), &[length], writer];
    Some([head.concat(), record].concat())
}

#[cfg(test)]
#[path = "crypt_tests.rs"]
mod tests;
