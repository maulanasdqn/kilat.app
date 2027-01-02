use super::*;
use crate::domain::source_search::{SearchOutcome, SearchState};

fn build_brand(country: &str, follows: &[&str]) -> WatchedBrand {
    WatchedBrand {
        countries: vec![country.into()],
        product_types: vec!["Coffee beans".into()],
        follows: follows.iter().map(ToString::to_string).collect(),
        ..WatchedBrand::default()
    }
}

#[test]
fn build_shared_search() {
    let brands = [
        build_brand("US", &["Harbor Roast"]),
        build_brand("US", &["harbor  roast", "Mill Lane"]),
    ];
    let part = build_daily_part(&brands, (Vec::new(), &SourceSwitch::default()), 10);
    let words: Vec<(&str, bool)> = part
        .topics
        .iter()
        .map(|topic| (topic.word.as_str(), topic.is_name))
        .collect();
    let wanted = [
        ("harbor roast", true),
        ("coffee beans", false),
        ("mill lane", true),
    ];
    assert_eq!((words.as_slice(), part.left), (wanted.as_slice(), 0));
}

#[test]
fn start_next_part() {
    let brands = [build_brand("US", &["Harbor Roast", "Mill Lane"])];
    let first = build_daily_part(&brands, (Vec::new(), &SourceSwitch::default()), 2);
    assert_eq!((first.topics.len(), first.left), (2, 1));
    let last = build_daily_part(&brands, (first.topics, &SourceSwitch::default()), 2);
    assert_eq!((last.topics.len(), last.left), (1, 0));
}

#[test]
fn list_indonesia_shops() {
    let sources = |code: &str| {
        let topics = build_brand(code, &["Pine"]).list_product_topics();
        topics
            .into_iter()
            .map(|topic| topic.source)
            .collect::<Vec<_>>()
    };
    assert_eq!(sources("US"), ["meta_ads"]);
    assert_eq!(sources("ID"), ["meta_ads", "tokopedia", "lazada"]);
}

#[test]
fn reject_long_word() {
    let long = "a".repeat(101);
    let part = build_daily_part(
        &[build_brand("US", &[&long, " "])],
        (Vec::new(), &SourceSwitch::default()),
        10,
    );
    assert_eq!(part.topics.len(), 1);
}

#[test]
fn find_returned_person() {
    let now = Utc::now();
    let build = |days: i64| BrandProfile {
        opened_at: Some(now - Duration::days(days)),
        ..BrandProfile::default()
    };
    assert!(build(15).is_back(now) && build(15).is_new_visit(now));
    assert!(!build(13).is_back(now) && build(13).is_new_visit(now));
    assert!(!build(0).is_new_visit(now));
    let first = BrandProfile::default();
    assert!(first.is_new_visit(now) && !first.is_back(now));
}

#[test]
fn accept_brand_ads() {
    let topic = SearchTopic::build_for_name("Harbor Roast", "US");
    assert!(topic.is_brand_match(Some("HARBOR ROAST ")));
    assert!(!topic.is_brand_match(Some("Harbor Hotel")) && !topic.is_brand_match(None));
    let word = SearchTopic::build(META_SOURCE, "Harbor Roast", Some("US"));
    assert!(word.is_brand_match(Some("Harbor Hotel")));
    assert!(SearchOutcome::build_found(0).is_look());
    assert_eq!(SearchOutcome::build_found(0).state, SearchState::Empty);
    assert!(!SearchOutcome::build_failed(None, Utc::now()).is_look());
}

#[test]
fn list_words_for_buyers() {
    let list = |country: &str| {
        let topics = build_brand(country, &[]).list_first_topics();
        let words = topics.into_iter().map(|topic| topic.word);
        words.collect::<Vec<_>>()
    };
    assert_eq!(list("US"), ["coffee beans"]);
    assert_eq!(list("DE"), ["kaffeebohnen"]);
    assert_eq!(list("BE"), ["koffiebonen", "café en grains"]);
    assert_eq!(list("ID"), ["coffee beans"]);
    assert!(WatchedBrand::default().list_first_topics().is_empty());
}

#[test]
fn remove_closed_sources() {
    let switch = SourceSwitch::parse("meta").expect("The name is correct.");
    let brands = [build_brand("ID", &["Kopi"])];
    let part = build_daily_part(&brands, (Vec::new(), &switch), 1);
    assert!(part.topics.iter().all(|topic| topic.source != META_SOURCE));
    assert_eq!((part.topics.len(), part.left), (1, 1));
}
