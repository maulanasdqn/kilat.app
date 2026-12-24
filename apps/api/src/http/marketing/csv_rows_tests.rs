use chrono::Utc;
use kilat_core::domain::ad_list::Advertiser;

use super::*;

fn build_advertiser(brand: &str) -> Advertiser {
    Advertiser {
        brand: brand.into(),
        ad_count: 4,
        video_count: 1,
        first_started_at: None,
        longest_days: Some(120),
        landing_domain: None,
        shop_id: None,
        last_seen_at: Utc::now(),
    }
}

#[test]
fn csv_starts_with_the_columns() {
    let rows = [build_advertiser("Glow")]
        .iter()
        .map(build_advertiser_row)
        .collect::<Vec<_>>();
    let text = build_csv(&ADVERTISER_COLUMNS, rows.into_iter()).expect("The CSV did not build.");
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("brand,ad_count,video_count,longest_days,landing_domain,last_seen_at")
    );
    assert!(lines
        .next()
        .is_some_and(|line| line.starts_with("Glow,4,1,120,,")));
}

#[test]
fn csv_quotes_a_comma() {
    let rows = [build_advertiser("Glow, Inc")]
        .iter()
        .map(build_advertiser_row)
        .collect::<Vec<_>>();
    let text = build_csv(&ADVERTISER_COLUMNS, rows.into_iter()).expect("The CSV did not build.");
    assert!(text.contains("\"Glow, Inc\",4"));
}

#[test]
fn csv_writes_the_price_as_a_person_reads_it() {
    assert_eq!(write_price(Some(3900), "USD"), "39.00");
    assert_eq!(write_price(Some(1905), "SGD"), "19.05");
    assert_eq!(write_price(Some(125_000), "IDR"), "125000");
    assert_eq!(write_price(None, "USD"), "");
}
