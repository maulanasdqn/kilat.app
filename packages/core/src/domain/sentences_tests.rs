use super::split_sentences;
use crate::domain::post_check::replace_part;

fn list_whole(texts: &[&str]) {
    for text in texts {
        assert_eq!(split_sentences(text), [*text]);
    }
}

#[test]
fn join_german_dates() {
    let text = "Ab dem 3. Januar rösten wir wieder. House blend 340 g kostet 57,00 €.";
    let sentences = split_sentences(text);
    assert_eq!(
        sentences,
        [
            "Ab dem 3. Januar rösten wir wieder.",
            "House blend 340 g kostet 57,00 €."
        ]
    );
    let rest = replace_part(text, &sentences[0], "");
    assert_eq!(rest, "House blend 340 g kostet 57,00 €.");
}

#[test]
fn join_short_forms() {
    list_whole(&[
        "Come by at 8 a.m. tomorrow",
        "Open from 8 a.m. Monday to Friday.",
        "ca. 20 Tüten am Tag, z. B. House blend",
        "Dr. Lee drinks it (z.B. House blend).",
        "Roasted on Jan. 3 in the U.S. Army hall.",
        "Il y a env. 20 sachets.",
        "Is it good?! yes",
        "Abierto a las 8 a. m. cada día.",
    ]);
}

#[test]
fn split_full_sentences() {
    let sentences = split_sentences(
        "Fresh beans in 2026. Bags of 340 g. Only $18. Try it! Is it good? Yes…\nOne bag",
    );
    assert_eq!(
        sentences,
        [
            "Fresh beans in 2026.",
            "Bags of 340 g.",
            "Only $18.",
            "Try it!",
            "Is it good?",
            "Yes…",
            "One bag"
        ]
    );
}

#[test]
fn split_small_text() {
    let sentences = split_sentences("we roast each day. it is fresh. come by at 8 a.m. tomorrow.");
    assert_eq!(
        sentences,
        [
            "we roast each day.",
            "it is fresh.",
            "come by at 8 a.m. tomorrow."
        ]
    );
}
