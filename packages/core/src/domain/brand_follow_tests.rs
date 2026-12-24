use chrono::Utc;

use super::*;

fn build_row(brand: &str, shop_id: Option<Uuid>) -> Advertiser {
    Advertiser {
        brand: brand.to_string(),
        ad_count: 4,
        video_count: 0,
        first_started_at: None,
        longest_days: Some(30),
        landing_domain: None,
        shop_id,
        last_seen_at: Utc::now(),
    }
}

#[test]
fn scope_reads_the_shop_and_the_name() {
    let id = Uuid::new_v4();
    let follows = BrandFollows {
        shop_ids: vec![id],
        names: vec!["Mill Lane".into()],
    };
    let rows = [
        build_row("Harbor", Some(id)),
        build_row(" mill lane", None),
        build_row("Pine", None),
    ];
    let count = |scope: &BrandScope| rows.iter().filter(|row| scope.is_match(row)).count();
    assert_eq!(count(&BrandScope::Only(follows.clone())), 2);
    assert_eq!(count(&BrandScope::Except(follows)), 1);
    assert_eq!(count(&BrandScope::All), 3);
}

#[test]
fn keeps_a_followed_brand_with_no_ad() {
    let names = ["Pine".to_string(), "Mill Lane".to_string()];
    let followed = build_followed(&[], &names, &[build_row("mill lane", None)]);
    assert_eq!(followed[0].brand, "mill lane");
    assert_eq!(
        (followed[1].brand.as_str(), followed[1].ad_count),
        ("Pine", 0)
    );
}

#[test]
fn refuses_an_empty_brand_name() {
    assert!(validate_brand_name("  ").is_err());
    assert_eq!(validate_brand_name(" Pine ").ok().as_deref(), Some("Pine"));
}
