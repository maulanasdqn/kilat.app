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

#[test]
fn find_bad_links() {
    let mut facts = BrandFacts::default();
    let open = ["Cures acne".to_string(), "Kills germs".to_string()];
    assert_eq!(facts.find_bad_link(&open), None);
    facts.set_link("Cures acne", "candle-study.example".to_string());
    facts.set_link("Kills germs", "my study".to_string());
    assert_eq!(facts.find_bad_link(&open), Some(1));
    for link in ["ftp://a.example", "study", "a b.example"] {
        assert!(!is_web_link(link), "{link}");
    }
    assert!(is_web_link(" http://a.example/study "));
}
