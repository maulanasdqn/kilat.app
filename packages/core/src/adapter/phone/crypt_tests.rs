use super::*;

const TEXT: &[u8] = b"Time to post on Instagram";

#[test]
fn close_text_for_phone() {
    let random = SystemRandom::new();
    let own = EphemeralPrivateKey::generate(&ECDH_P256, &random).expect("A key was not made.");
    let reader = own
        .compute_public_key()
        .expect("The key has no public part.");
    let phone = Phone {
        address: "https://web.push.apple.com/a".to_string(),
        public_key: URL_SAFE_NO_PAD.encode(reader.as_ref()),
        secret: URL_SAFE_NO_PAD.encode([7; 16]),
    };
    let body = close_text(&phone, TEXT).expect("The text was not encrypted.");
    assert_eq!(body[16..21], [0, 0, 16, 0, 65]);
    let (salt, writer, mut record) = (&body[..16], &body[21..86], body[86..].to_vec());
    let other = UnparsedPublicKey::new(&ECDH_P256, writer);
    let secret = agree_ephemeral(own, &other, |shared| {
        build_shared_secret(shared, (&[7; 16], reader.as_ref(), writer))
    });
    let secret = secret.ok().flatten().expect("The secret is not known.");
    let source = Salt::new(HKDF_SHA256, salt).extract(&secret);
    let key: [u8; 16] = build_bytes(&source, &[KEY_LABEL]).expect("The key is not known.");
    let nonce: [u8; 12] = build_bytes(&source, &[NONCE_LABEL]).expect("The nonce is not known.");
    let key = LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &key).expect("The key is wrong."));
    let nonce = Nonce::assume_unique_for_key(nonce);
    let text = key.open_in_place(nonce, Aad::empty(), &mut record);
    let text = text.expect("The text was not read.");
    assert_eq!(text, [TEXT, &[LAST_RECORD]].concat());
}

#[test]
fn reject_wrong_key() {
    let phone = Phone {
        address: String::new(),
        public_key: "abc".to_string(),
        secret: "abc".to_string(),
    };
    assert!(close_text(&phone, TEXT).is_none());
}

#[test]
fn build_known_secret() {
    let decode = |text: &str| URL_SAFE_NO_PAD.decode(text).expect("The text is wrong.");
    let shared = decode("kyrL1jIIOHEzg3sM2ZWRHDRB62YACZhhSlknJ672kSs");
    let secret = decode("BTBZMqHH6r4Tts7J_aSIgg");
    let reader = decode(
        "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
    );
    let writer = decode(
        "BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8",
    );
    let found =
        build_shared_secret(&shared, (&secret, &reader, &writer)).expect("The secret is wrong.");
    let wanted = decode("S4lYMb_L0FxCeq0WhDx813KgSYqU26kOyzWUdsXYyrg");
    assert_eq!(found.to_vec(), wanted);
    let salt: [u8; 16] = decode("DGv6ra1nlYgDCS1FRnbzlw")
        .try_into()
        .expect("The salt has a wrong length.");
    let text = b"When I grow up, I want to be a watermelon";
    let record = close_record((&found, &salt), text).expect("The record was not made.");
    let start = "8pfeW0KbunFT06SuDKoJH9Ql87S1QUrdirN6GcG7sFz1y1sqLgVi1VhjVkHsUoEsbI_0LpXMuGvnzQ";
    assert_eq!(URL_SAFE_NO_PAD.encode(record), start);
}
