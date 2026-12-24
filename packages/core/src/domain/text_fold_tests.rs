use super::*;

#[test]
fn fold_text_without_accents() {
    assert_eq!(fold_text("CAFÉ Crème"), "cafe creme");
    assert_eq!(fold_text("Cafe\u{301}"), "cafe");
    assert_eq!(fold_text("Weiß Łódź Smørrebrød"), "weiss lodz smorrebrod");
    assert_eq!(fold_text("Größe 250 g"), "grosse 250 g");
}

#[test]
fn build_both_spellings() {
    let text = build_search_text(&[Some("Rösterei Süd"), None, Some("Beans")]);
    assert_eq!(text, "rosterei sud\nroesterei sued\nbeans");
}

#[test]
fn fold_other_scripts() {
    let text = build_search_text(&[Some("コーヒー豆 가방")]);
    assert!(text.contains(&fold_text("가방")));
    assert!(text.contains(&fold_text("コーヒー")));
}
