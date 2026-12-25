use super::*;
use crate::domain::product_type::{find_types, list_type_names};

#[test]
fn list_words_of_buyers() {
    let list = |country: &str| list_search_words("Coffee beans", country);
    assert_eq!(list("DE"), ["kaffeebohnen"]);
    assert_eq!(list("BE"), ["koffiebonen", "café en grains"]);
    assert_eq!(list("US"), ["Coffee beans"]);
    assert_eq!(list("PL"), ["Coffee beans"]);
    assert_eq!(
        list_search_words("tea", "DE"),
        ["grüner tee", "schwarzer tee"]
    );
    assert_eq!(list_search_words("Tea", "FR"), ["thé vert", "thé noir"]);
    assert_eq!(list_search_words("Tea", "BE"), ["groene thee", "thé vert"]);
    assert_eq!(list_search_words("Bienenwachs", "DE"), ["Bienenwachs"]);
}

#[test]
fn list_words_of_brand() {
    let brewery = ["bier".to_string()];
    let list =
        |country: &str, words: &[String]| list_brand_words("Wine and beer", country, ("de", words));
    assert_eq!(list("DE", &brewery), ["bier"]);
    assert_eq!(list("FR", &brewery), ["bière"]);
    assert_eq!(list("US", &brewery), ["craft beer"]);
    assert_eq!(list("PL", &brewery), ["craft beer"]);
    assert_eq!(list("DE", &[]), ["wein", "bier"]);
    let herbal = ["kräutertee".to_string()];
    assert_eq!(
        list_brand_words("Tea", "DE", ("de", &herbal)),
        ["kräutertee"]
    );
    let other = list_brand_words("Tea", "US", ("de", &brewery));
    assert_eq!(other, ["green tea", "black tea"]);
    assert_eq!(list_brand_words("Beeswax", "DE", ("de", &[])), ["Beeswax"]);
}

#[test]
fn list_different_brand_words() {
    let list = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(ToString::to_string).collect();
        list_brand_words("Coffee beans", "US", ("en", &words))
    };
    let near = ["coffee bean", "whole bean coffee", "whole bean"];
    assert_eq!(list(&near), ["coffee bean"]);
    let other = ["whole bean coffee", "coffee beans", "espresso beans"];
    assert_eq!(list(&other), other);
    let tea = ["green tea".to_string(), "herbal tea".to_string()];
    assert_eq!(list_brand_words("Tea", "US", ("en", &tea)), tea);
}

#[test]
fn match_words_with_types() {
    for name in list_type_names() {
        for country in ["DE", "FR", "ES", "IT", "NL"] {
            let words = list_search_words(name, country);
            for word in words {
                let types = find_types(&word);
                assert!(types.contains(&name), "{name} {country} {word}");
            }
        }
        for word in list_brand_words(name, "US", ("", &[])) {
            assert!(find_types(&word).contains(&name), "{name} {word}");
        }
    }
}
