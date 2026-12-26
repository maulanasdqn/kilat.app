use super::*;

#[test]
fn find_gift_in_text() {
    for text in [
        "a gift for coffee people",
        "gift set",
        "small gifts",
        "das geschenkset für kaffee",
        "coffret cadeau",
        "caja de regalo",
    ] {
        assert!(has_gift_word(text), "{text}");
    }
    for text in [
        "die dose ist giftfrei",
        "die dose enthält kein gift",
        "a gifted roaster",
        "coffee grinder",
    ] {
        assert!(!has_gift_word(text), "{text}");
    }
}
