use super::*;

fn replace(text: &str, (old, new): (i64, i64), language: &str) -> Option<String> {
    let change = PriceChange {
        old,
        new,
        currency: if language == "Japanese" { "JPY" } else { "EUR" },
        language,
    };
    replace_price(text, change)
}

#[test]
fn find_price_in_words() {
    assert!(has_price("Try one bag for $14.", (1_400, "USD")));
    assert!(has_price("Nur 14,00 \u{20ac}!", (1_400, "EUR")));
    assert!(has_price("Only $1,299 now", (129_900, "USD")));
    assert!(!has_price("Try 250 g for $14.50", (1_400, "USD")));
    assert!(has_price("\u{ff1a}1,400\u{5186}", (1_400, "JPY")));
}

#[test]
fn replace_price_in_same_form() {
    let cases = [
        ("Only $14.", (1_400, 1_700), "English", "Only $17."),
        ("Only $14.00.", (1_400, 1_700), "English", "Only $17.00."),
        ("Only $14.", (1_400, 1_750), "English", "Only $17.50."),
        (
            "Nur 14 \u{20ac}",
            (1_400, 1_750),
            "German",
            "Nur 17,50 \u{20ac}",
        ),
        (
            "Nur 14,90 \u{20ac}",
            (1_490, 1_600),
            "German",
            "Nur 16,00 \u{20ac}",
        ),
        ("Now $1,299!", (129_900, 134_900), "English", "Now $1,349!"),
        (
            "Jetzt 999 Euro",
            (99_900, 104_900),
            "German",
            "Jetzt 1049 Euro",
        ),
        ("\u{a5}1,400", (1_400, 1_600), "Japanese", "\u{a5}1,600"),
    ];
    for (old, prices, language, new) in cases {
        assert_eq!(replace(old, prices, language).as_deref(), Some(new));
    }
}

#[test]
fn change_only_the_price() {
    let text = "14 days, 14 g, for 14 \u{20ac}";
    let new = replace(text, (1_400, 1_700), "English");
    assert_eq!(new.as_deref(), Some("14 days, 14 g, for 17 \u{20ac}"));
    assert_eq!(replace("Ready in 14 days", (1_400, 1_700), "English"), None);
}
