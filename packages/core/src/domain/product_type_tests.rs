use super::*;

fn find_fit(name: &str, text: &str) -> Option<String> {
    TypeMatcher::build(&[name.to_string()]).find_match(text)
}

#[test]
fn match_whole_type_phrase() {
    let fits = |text: &str| find_fit("Coffee beans", text).is_some();
    assert!(fits("Fresh whole bean coffee, roasted on Monday"));
    assert!(fits("Our COFFEE BEANS ship free"));
    assert!(!fits("The softest bean bag chair for your home"));
    assert!(!fits("A coffee table made of oak"));
}

#[test]
fn match_type_each_language() {
    for text in [
        "Biji kopi Gayo 250 gram",
        "Frische Kaffeebohnen aus Berlin",
        "Café en grains livré chez vous",
        "Café en grano recién tostado",
        "Verse koffiebonen in huis",
    ] {
        let found = find_fit("coffee beans", text);
        assert_eq!(found.as_deref(), Some("Coffee beans"), "{text}");
    }
}

#[test]
fn read_own_product_type() {
    assert!(find_fit("Beekeeping suits", "A beekeeping suit for summer").is_some());
    assert!(find_fit("Beekeeping suits", "Swim suits for summer").is_none());
}

#[test]
fn sort_types_of_shop() {
    let titles = [
        "Whole bean coffee, Ethiopia",
        "Ground coffee, Sumatra",
        "Coffee grinder",
        "Logo sticker",
    ];
    assert_eq!(
        build_top_types(titles.into_iter()),
        ["Coffee beans", "Coffee makers"]
    );
}

#[test]
fn validate_unique_type_names() {
    let names: Vec<&str> = list_types().iter().map(|known| known.name).collect();
    let rows = TYPE_ROWS.lines().filter(|row| !row.trim().is_empty());
    assert_eq!(names.len(), rows.count());
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), names.len());
    let mut phrases = list_types().iter().flat_map(|known| &known.phrases);
    assert!(phrases.all(|phrase| phrase.trim().chars().count() > 2));
}
