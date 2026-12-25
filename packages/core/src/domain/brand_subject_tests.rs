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

#[test]
fn build_product_with_picture() {
    let mut subject = BrandSubject::default();
    subject.words.text = "Our budget app".into();
    subject.words.price = "$4.99 a month".into();
    assert_eq!(subject.build_product(), None);
    subject.pictures = vec!["images/new".into(), "images/old".into()];
    let product = subject.build_product().expect("The brand has a picture.");
    assert_eq!(product.title, "Our budget app");
    assert_eq!(product.build_text(), "Price: $4.99 a month");
    assert_eq!(product.image_key.as_deref(), Some("images/new"));
}
