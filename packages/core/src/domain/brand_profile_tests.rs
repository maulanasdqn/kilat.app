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
fn validate_finds_missing_field() {
    assert!(build_details().validate_full().is_ok());
    let bare_brand = BrandDetails {
        offer: String::new(),
        ..build_details()
    };
    let error = bare_brand.validate_full().expect_err("The offer is empty.");
    assert!(error.to_string().contains("Write what you sell."));
    let draft = BrandDetails {
        step: SetupStep::Check,
        ..BrandDetails::default()
    };
    assert!(draft.validate_full().is_ok());
}

#[test]
fn validate_keeps_three_types() {
    let names = ["Tea", " Tea ", "", "Snacks", "Drinks", "Books"];
    let details = BrandDetails {
        product_types: names.map(String::from).to_vec(),
        ..build_details()
    };
    let clean = details.build_clean();
    assert_eq!(clean.product_types, ["Tea", "Snacks", "Drinks"]);
}

#[test]
fn format_long_text_end() {
    assert_eq!(
        format_short_text("Fresh  coffee, for home", 14),
        "Fresh coffee"
    );
    assert_eq!(format_short_text("Fresh coffee", 14), "Fresh coffee");
}
