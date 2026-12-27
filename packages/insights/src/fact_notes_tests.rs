use super::*;

#[test]
fn build_notes_for_facts() {
    let mut facts = PostFacts::default();
    assert_eq!(build_fact_notes(&facts), "");
    facts.facts_of_the_brand = vec!["We roast on Monday".to_string()];
    assert_eq!(build_fact_notes(&facts), LIST_NOTE);
    facts.way_to_buy = Some("Order online".to_string());
    let notes = build_fact_notes(&facts);
    assert!(notes.contains("facts_of_the_brand") && notes.contains("way_to_buy"));
}

#[test]
fn build_note_for_price() {
    let mut facts = PostFacts {
        price: Some("$21.00".to_string()),
        ..PostFacts::default()
    };
    assert_eq!(build_fact_notes(&facts), "");
    facts.price = Some("From $21.00".to_string());
    assert_eq!(build_fact_notes(&facts), PRICE_NOTE);
}
