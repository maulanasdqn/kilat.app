use super::*;

fn build_details() -> BrandDetails {
    BrandDetails {
        step: SetupStep::Rivals,
        name: "Northbeam".into(),
        offer: "Whole bean coffee".into(),
        product_types: vec!["Coffee beans".into()],
        ..BrandDetails::default()
    }
}

#[test]
fn asks_for_the_missing_field_after_the_check() {
    assert!(build_details().validate_full().is_ok());
    let no_offer = BrandDetails {
        offer: String::new(),
        ..build_details()
    };
    let error = no_offer.validate_full().expect_err("The offer is empty.");
    assert!(error.to_string().contains("Write what you sell."));
    let draft = BrandDetails {
        step: SetupStep::Check,
        ..BrandDetails::default()
    };
    assert!(draft.validate_full().is_ok());
}

#[test]
fn keeps_three_product_types_one_time_each() {
    let names = ["Tea", " Tea ", "", "Snacks", "Drinks", "Books"];
    let details = BrandDetails {
        product_types: names.map(String::from).to_vec(),
        ..build_details()
    };
    let clean = details.build_clean();
    assert_eq!(clean.product_types, ["Tea", "Snacks", "Drinks"]);
}

#[test]
fn cuts_a_long_text_at_a_word() {
    assert_eq!(trim_text("Fresh  coffee, for home", 14), "Fresh coffee");
    assert_eq!(trim_text("Fresh coffee", 14), "Fresh coffee");
}
