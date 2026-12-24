use super::*;
use crate::domain::brand_owner::AdOwner;

fn build_group(brand: &str, landing: Option<&str>, ad_count: i64) -> AdGroup {
    AdGroup {
        brand: Some(brand.to_string()),
        landing_domain: landing.map(str::to_string),
        ad_count,
        video_count: 0,
        first_started_at: None,
        longest_days: Some(ad_count),
        last_seen_at: Utc::now(),
    }
}

fn build_shop(domain: &str, name: &str) -> BrandShop {
    BrandShop {
        id: Uuid::new_v4(),
        domain: domain.to_string(),
        name: name.to_string(),
    }
}

fn build_index() -> BrandIndex {
    let groups = vec![
        build_group("Harbor Roast", Some("harbor.example"), 12),
        build_group("HARBOR ROAST", Some("instagram.example"), 2),
        build_group("Harbor Roast", None, 1),
        build_group("Harbor Roast", Some("other.example"), 5),
        build_group("Maya Eats", Some("harbor.example"), 3),
        build_group("Maya Eats", None, 4),
    ];
    let shops = vec![
        build_shop("harbor.example", "Harbor Roast"),
        build_shop("other.example", "Harbor Boats"),
    ];
    BrandIndex::new(groups, shops)
}

fn count_owned(index: &BrandIndex, owner: &AdOwner) -> i64 {
    let matched = index
        .groups
        .iter()
        .filter(|group| owner.is_match(group.brand.as_deref(), group.landing_domain.as_deref()));
    matched.map(|group| group.ad_count).sum()
}

#[test]
fn brand_has_one_number_in_all_places() {
    let index = build_index();
    let rows = index.build_advertisers();
    let row = rows.iter().find(|row| row.brand == "Harbor Roast");
    let row = row.expect("The brand is missing.");
    assert_eq!(row.ad_count, 18);
    let shop_id = row.shop_id.expect("The shop is missing.");
    assert_eq!(index.count_shop_ads().get(&shop_id), Some(&18));
    let by_name = index.find_brand_owner("harbor roast");
    assert_eq!(by_name, index.find_domain_owner("harbor.example"));
    assert_eq!(count_owned(&index, &by_name), 18);
}

#[test]
fn brand_without_shop_counts_by_name() {
    let index = build_index();
    let rows = index.build_advertisers();
    let row = rows.iter().find(|row| row.brand == "Maya Eats");
    assert_eq!(row.map(|row| row.ad_count), Some(7));
    assert_eq!(count_owned(&index, &index.find_brand_owner("Maya Eats")), 7);
}

#[test]
fn shared_shop_name_does_not_mix_companies() {
    let groups = vec![
        build_group("Harbor", Some("one.example"), 2),
        build_group("Harbor", None, 9),
    ];
    let shops = vec![
        build_shop("one.example", "Harbor"),
        build_shop("two.example", "Harbor"),
    ];
    let index = BrandIndex::new(groups, shops);
    assert_eq!(
        count_owned(&index, &index.find_domain_owner("one.example")),
        2
    );
    let rows = index.build_advertisers();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ad_count, 11);
}
