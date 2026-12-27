use super::*;

fn build_facts() -> BrandFacts {
    BrandFacts {
        way_to_buy: "Call or text us".to_string(),
        price: String::new(),
        others: vec!["We come to you".to_string(), " ".to_string()],
        ..BrandFacts::default()
    }
}

#[test]
fn count_filled_facts() {
    let mut facts = build_facts();
    assert_eq!(facts.format_count(), "2 facts");
    assert!(facts.has_few());
    facts.price = "From $8".to_string();
    assert!(!facts.has_few());
    assert_eq!(BrandFacts::default().format_count(), "");
}

#[test]
fn remove_one_fact() {
    let mut facts = build_facts();
    facts.remove_empty();
    let keys: Vec<FactKey> = facts.list_rows().into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys, [FactKey::Way, FactKey::Other(0)]);
    facts.remove(FactKey::Way);
    facts.remove(FactKey::Other(4));
    facts.remove(FactKey::Other(0));
    assert_eq!(facts, BrandFacts::default());
}
