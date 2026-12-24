use super::*;

fn find_fit(name: &str, text: &str) -> Option<String> {
    TypeMatcher::build(&[name.to_string()]).find_match(text)
}

#[test]
fn compares_the_type_and_not_one_word() {
    let fits = |text: &str| find_fit("Coffee beans", text).is_some();
    assert!(fits("Fresh whole bean coffee, roasted on Monday"));
    assert!(fits("Our COFFEE BEANS ship free"));
    assert!(!fits("The softest bean bag chair for your home"));
    assert!(!fits("A coffee table made of oak"));
}

#[test]
fn compares_in_more_than_one_language() {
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
fn reads_a_type_that_is_not_in_the_list() {
    assert!(find_fit("Beekeeping suits", "A beekeeping suit for summer").is_some());
    assert!(find_fit("Beekeeping suits", "Swim suits for summer").is_none());
}

#[test]
fn ranks_the_types_of_a_shop() {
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
fn each_type_has_its_own_name_and_phrases() {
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
