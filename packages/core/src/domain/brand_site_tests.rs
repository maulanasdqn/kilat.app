use super::*;

fn build_item(title: &str, kind: Option<&str>) -> SiteItem {
    SiteItem {
        title: title.into(),
        kind: kind.map(str::to_string),
    }
}

#[test]
fn fills_the_brand_from_the_site() {
    let site = SiteProfile {
        title: Some("Fresh coffee at home | North Beam".into()),
        description: Some("Fresh roasted beans by subscription".into()),
        language: Some("en-US".into()),
        items: vec![
            build_item("Ethiopia, 250 g", Some("Coffee Beans")),
            build_item("Whole bean coffee, Sumatra", None),
            build_item("Hand coffee grinder", None),
        ],
        ..SiteProfile::default()
    };
    let details = site.build_details("www.north-beam.example");
    assert_eq!(details.step, SetupStep::Check);
    assert_eq!(details.name, "North Beam");
    assert_eq!(details.website.as_deref(), Some("north-beam.example"));
    assert_eq!(details.offer, "Fresh roasted beans by subscription");
    assert_eq!(details.language.as_deref(), Some("en"));
    assert_eq!(details.product_types, ["Coffee beans", "Coffee makers"]);
}

#[test]
fn names_the_brand_after_the_address() {
    let details = SiteProfile::default().build_details("mill-lane.example");
    assert_eq!(details.name, "Mill Lane");
    assert_eq!(details.language, None);
}

#[test]
fn reads_the_type_from_one_sentence() {
    let details = build_told_details("Northbeam", "Coffee beans for people at home");
    assert_eq!(details.product_types, ["Coffee beans"]);
    assert_eq!(details.website, None);
}
