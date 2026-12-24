use super::*;

fn build_draft(name: &str, offer: &str, types: &[&str]) -> BrandDetails {
    BrandDetails {
        name: name.into(),
        offer: offer.into(),
        product_types: types.iter().map(|name| (*name).to_string()).collect(),
        ..BrandDetails::default()
    }
}

#[test]
fn finds_the_first_missing_field() {
    let missing = |name, offer, types| find_missing_field(&build_draft(name, offer, types));
    assert_eq!(missing(" ", "Beans", &["Coffee"]), Some(BrandField::Name));
    assert_eq!(missing("Pine", "", &["Coffee"]), Some(BrandField::Offer));
    assert_eq!(missing("Pine", "Beans", &[]), Some(BrandField::Types));
    assert_eq!(missing("Pine", "Beans", &["Coffee"]), None);
}

#[test]
fn keeps_choices_under_the_limit() {
    let mut chosen = vec!["Coffee".to_string()];
    change_choice(&mut chosen, "Tea", 2);
    change_choice(&mut chosen, "Honey", 2);
    assert_eq!(chosen, ["Coffee", "Tea"]);
    change_choice(&mut chosen, "coffee", 2);
    assert_eq!(chosen, ["Tea"]);
}

#[test]
fn shows_chosen_types_first() {
    let known = ["Coffee".to_string(), "Tea".to_string()];
    let choices = list_type_choices(&["Tea".to_string(), "Honey".to_string()], &known);
    assert_eq!(choices, ["Tea", "Honey", "Coffee"]);
}

#[test]
fn says_why_an_ad_fits() {
    let sells = FitReason::Sells("Coffee beans".into());
    assert_eq!(format_reason(&sells), "Also sells coffee beans");
    let follows = FitReason::Follows("Harbor Roast".into());
    assert_eq!(format_reason(&follows), "You follow Harbor Roast");
}

#[test]
fn says_when_few_ads_fit() {
    assert_eq!(format_ideas_title(0), "We found no ad that fits yet");
    assert_eq!(format_ideas_title(1), "We found only 1 ad");
    assert_eq!(format_ideas_title(3), "Three ads to learn from");
}
