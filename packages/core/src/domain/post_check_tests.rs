use super::*;

const FACTS: &str = "Northbeam\nHouse Blend 250 g\n14.00 USD\nRoasted on Monday";

fn build_words(text: &str) -> PostWords {
    PostWords {
        first_line: "Roasted Monday. In your cup on Thursday.".to_string(),
        text: text.to_string(),
        last_line: "Try one bag for $14".to_string(),
    }
}

fn build_ad(body: &str) -> AdDraft {
    serde_json::from_value(serde_json::json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": "Fresh",
        "brand": "Harbor Roast", "body": body,
    }))
    .expect("The ad is not valid.")
}

#[test]
fn split_words_into_sentences() {
    let words = build_words("Ours do. It costs 3.50 now");
    let sentences = list_sentences(&words);
    let wanted = [
        "Roasted Monday.",
        "In your cup on Thursday.",
        "Ours do.",
        "It costs 3.50 now",
        "Try one bag for $14",
    ];
    assert_eq!(sentences, wanted);
}

#[test]
fn find_number_without_source() {
    assert!(!has_unknown_number("Try 250 g for $14", FACTS));
    assert!(!has_unknown_number("Nur 14,00 €", FACTS));
    assert!(has_unknown_number("Now 20% off", FACTS));
    assert!(has_unknown_number("For 14.50 only", FACTS));
}

#[test]
fn find_copy_of_ad() {
    let copied = build_words("Your coffee is SIX months old today.");
    let ad = build_ad("Your coffee is six months old. Ours is not");
    assert!(is_too_close(&copied, &ad, FACTS));
    let own = build_words("Ask when your beans were roasted.");
    assert!(!is_too_close(&own, &ad, FACTS));
    let short = build_words("Good coffee starts here.");
    assert!(is_too_close(
        &short,
        &build_ad("Good coffee starts here"),
        FACTS
    ));
    let fact = build_words("It is roasted on Monday.");
    assert!(!is_too_close(&fact, &build_ad("Roasted on Monday"), FACTS));
    let named = build_words("Better than Harbor Roast.");
    assert!(is_too_close(&named, &ad, FACTS));
}

#[test]
fn replace_one_sentence() {
    let words = build_words("Ours do.\nMost bags do not. We roast it.");
    let changed = replace_sentence(&words, "Most bags do not.", "We say it.");
    assert_eq!(changed.text, "Ours do.\nWe say it. We roast it.");
    let removed = replace_sentence(&words, "Most bags do not.", "");
    assert_eq!(removed.text, "Ours do.\nWe roast it.");
}

#[test]
fn hide_unsafe_replacement() {
    let claim = build_true_claim("It is the best", "Sold 900 times", FACTS);
    assert_eq!(claim.true_sentence, None);
    let claim = build_true_claim("It is the best", "Roasted on Monday", FACTS);
    assert_eq!(claim.true_sentence.as_deref(), Some("Roasted on Monday"));
}

#[test]
fn format_price_of_product() {
    let product = PostProduct {
        price: Some(1_450),
        currency: "EUR".to_string(),
        ..PostProduct::default()
    };
    assert_eq!(product.format_price().as_deref(), Some("\u{20ac}14.50"));
    assert_eq!(PostProduct::default().format_price(), None);
}
