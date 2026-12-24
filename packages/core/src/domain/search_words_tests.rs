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
fn match_words_with_types() {
    for name in list_type_names() {
        for country in ["DE", "FR", "ES", "IT", "NL"] {
            let words = list_search_words(name, country);
            for word in words {
                let types = find_types(&word);
                assert!(types.contains(&name), "{name} {country} {word}");
            }
        }
    }
}
