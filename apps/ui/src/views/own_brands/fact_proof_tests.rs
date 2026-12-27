use super::*;

#[test]
fn set_link_of_fact() {
    let mut facts = BrandFacts::default();
    facts.set_link("Cures acne", "https://a.example".to_string());
    facts.set_link("Cures acne", "https://b.example".to_string());
    assert_eq!(facts.links.len(), 1);
    assert_eq!(facts.find_link("Cures acne"), "https://b.example");
    facts.set_link("Cures acne", " ".to_string());
    assert_eq!(facts.links, []);
    assert_eq!(facts.find_link("Cures acne"), "");
}
