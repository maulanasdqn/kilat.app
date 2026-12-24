use chrono::Utc;

use super::*;
use crate::domain::marketing::AdDraft;

fn build_ad(brand: &str, days: i64, country: &str) -> Ad {
    let draft = serde_json::json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": brand,
        "brand": brand, "body": "Whole bean coffee", "countries": [country],
        "image_url": "https://img.example/1.jpg",
    });
    Ad {
        id: Uuid::new_v4(),
        tenant_id: Uuid::nil(),
        details: serde_json::from_value::<AdDraft>(draft).expect("The draft is not valid."),
        product_types: Vec::new(),
        landing_domain: None,
        days_running: Some(days),
        last_seen_at: None,
        days_since_seen: None,
        shop_id: None,
        image_key: None,
        days_since_found: None,
        version_count: 1,
        live_count: 0,
        created_at: Utc::now(),
    }
}

fn build_taste() -> BrandTaste {
    BrandTaste {
        matcher: TypeMatcher::build(&["Coffee beans".to_string()]),
        countries: vec!["US".into()],
        own_name: "Northbeam".into(),
        rivals: vec!["harbor roast".into()],
        ..BrandTaste::default()
    }
}

fn list_brands(rows: &[FittingAd]) -> Vec<&str> {
    let brands = rows.iter().map(|row| row.ad.details.brand.as_deref());
    brands.map(Option::unwrap_or_default).collect()
}

#[test]
fn competitors_come_first_and_then_the_country() {
    let ads = vec![
        build_ad("Pine", 10, "US"),
        build_ad("Nordlicht", 300, "DE"),
        build_ad("Mill Lane", 90, "US"),
        build_ad("Harbor Roast", 5, "US"),
        build_ad("Northbeam", 400, "US"),
    ];
    let rows = build_fitting_ads(ads, &build_taste());
    assert_eq!(
        list_brands(&rows),
        ["Harbor Roast", "Mill Lane", "Pine", "Nordlicht"]
    );
    assert_eq!(rows[0].reason, FitReason::Follows("Harbor Roast".into()));
    assert_eq!(rows[1].reason, FitReason::Sells("Coffee beans".into()));
}

#[test]
fn one_brand_has_two_of_the_first_ten() {
    let mut ads: Vec<Ad> = (0..5)
        .map(|day| build_ad("Pine", 100 + day, "US"))
        .collect();
    let others = (0..9).map(|day| build_ad(&format!("Brand {day}"), day, "US"));
    ads.extend(others);
    let rows = build_fitting_ads(ads, &build_taste());
    let first = list_brands(&rows[..10]);
    assert_eq!(first.iter().filter(|brand| **brand == "Pine").count(), 2);
    assert_eq!(rows.len(), 14);
}

#[test]
fn leaves_out_empty_and_other_ads() {
    let mut empty = build_ad("Pine on coffee beans", 10, "US");
    empty.details.body = None;
    empty.details.image_url = None;
    let mut other = build_ad("Sofa House", 10, "US");
    other.details.body = Some("The softest bean bag chair".into());
    assert!(build_fitting_ads(vec![empty, other], &build_taste()).is_empty());
}

#[test]
fn a_hidden_ad_goes_and_its_brand_moves_down() {
    let hidden = build_ad("Pine", 90, "US");
    let mut taste = build_taste();
    taste.hidden.push(HiddenAd {
        ad_id: hidden.id,
        brand: "Pine".into(),
        product_type: Some("Coffee beans".into()),
    });
    let ads = vec![
        hidden,
        build_ad("Pine", 80, "US"),
        build_ad("Mill Lane", 3, "DE"),
    ];
    let rows = build_fitting_ads(ads, &taste);
    assert_eq!(list_brands(&rows), ["Mill Lane", "Pine"]);
}

#[test]
fn offers_each_competitor_one_time() {
    let ads = ["Pine", "Harbor Roast", "pine", "Mill Lane"].map(|name| build_ad(name, 9, "US"));
    let taste = build_taste();
    let rows = build_fitting_ads(ads.to_vec(), &taste);
    assert_eq!(build_rival_names(&rows, &taste, 6), ["Pine", "Mill Lane"]);
}
