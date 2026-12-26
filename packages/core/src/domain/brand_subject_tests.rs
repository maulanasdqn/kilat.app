use super::*;

fn build_details(name: &str, offer: &str) -> BrandDetails {
    BrandDetails {
        name: name.into(),
        offer: offer.into(),
        ..BrandDetails::default()
    }
}

fn show_text(name: &str, offer: &str) -> String {
    let shown = BrandSubject::default().build_shown(&build_details(name, offer));
    shown.words.text
}

#[test]
fn build_text_from_brand() {
    let text = show_text("Tally Jar", "A private budget app for iPhone.");
    assert_eq!(text, "Tally Jar, a private budget app for iPhone");
    let text = show_text("Quickforge", "Quickforge builds apps for a fixed price");
    assert_eq!(text, "Quickforge builds apps for a fixed price");
    assert_eq!(show_text("Tally Jar", "iOS apps"), "Tally Jar, iOS apps");
}

#[test]
fn use_text_of_person() {
    let mut subject = BrandSubject::default();
    subject.words.text = "Our budget app".into();
    let shown = subject.build_shown(&build_details("Tally Jar", "A budget app"));
    assert_eq!(shown.words.text, "Our budget app");
    assert_eq!(shown.words.example, "What is new at Tally Jar");
}
