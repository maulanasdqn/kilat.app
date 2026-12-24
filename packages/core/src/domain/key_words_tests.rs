use super::*;

#[test]
fn find_short_product_words() {
    let count = |title: &str, text: &str| count_key_matches(title, &list_key_words(text));
    for text in [
        "mug",
        "Our mugs",
        "A mug for the office",
        "Unsere MUGS sind da",
    ] {
        assert_eq!(count("Travel mug", text), 1, "{text}");
        assert_eq!(count("House Blend 250 g", text), 0, "{text}");
    }
    assert_eq!(count("Green teas", "New tea is here"), 1);
    assert_eq!(count("Steak knife", "tea"), 0);
    assert_eq!(count("Kaffeebohnen", "Kaffee für alle"), 1);
}

#[test]
fn list_words_with_meaning() {
    assert_eq!(list_key_words("The bag for your 20% off"), ["bag", "20"]);
    assert_eq!(list_key_words("Die Tasse für das Büro").len(), 2);
}

#[test]
fn match_most_words() {
    let text = "Our decaf is back, freshly roasted on Friday";
    assert!(has_most_words("The decaf is back on Friday.", text));
    assert!(!has_most_words(
        "Most bags do not tell you when they were roasted",
        text
    ));
    assert!(!has_most_words("It is for you.", text));
    assert!(!has_most_words("Our decaf is the best decaf.", text));
}
