use chrono::{DateTime, Duration, Utc};

use super::*;
use crate::domain::brand_news::{build_brand_news, NewsState};
use crate::domain::product_type::TypeMatcher;

fn build_ad(brand: &str, days: i64) -> Ad {
    let now = Utc::now();
    let draft = serde_json::json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": "Coffee for two",
        "brand": brand, "started_at": now - Duration::days(days),
    });
    Ad {
        id: Uuid::new_v4(),
        tenant_id: Uuid::nil(),
        details: serde_json::from_value(draft).expect("The draft is not valid."),
        product_types: Vec::new(),
        landing_domain: None,
        days_running: Some(days),
        last_seen_at: Some(now),
        days_since_seen: Some(0),
        shop_id: None,
        image_key: None,
        days_since_found: None,
        version_count: 1,
        live_count: 0,
        is_stopped: false,
        created_at: now,
    }
}

fn build_taste() -> BrandTaste {
    BrandTaste {
        own_name: "Northbeam".to_string(),
        rivals: ["Harbor Roast", "Mill Lane", "Northbeam"]
            .map(String::from)
            .to_vec(),
        ..BrandTaste::default()
    }
}

fn build_news(count: usize, ad: Ad) -> BrandNews {
    BrandNews {
        brand: ad.details.brand.clone().unwrap_or_default(),
        state: NewsState::New,
        ad_count: count,
        live_count: 0,
        ad: Some(ad),
    }
}

fn build_drop(name: &str, count: usize) -> PriceDrop {
    PriceDrop {
        shop_id: Uuid::from_u128(count as u128),
        shop_name: name.to_string(),
        count,
        since: DateTime::UNIX_EPOCH,
    }
}

fn list_keys(facts: &WeekFacts, sent: &[String]) -> Vec<String> {
    let changes = list_week_changes(facts.clone(), &build_taste(), sent);
    changes.iter().map(WeekChange::build_key).collect()
}

#[test]
fn sort_week_changes() {
    let (new, old) = (build_ad("Harbor Roast", 2), build_ad("Mill Lane", 93));
    let facts = WeekFacts {
        news: vec![build_news(4, new.clone())],
        drops: vec![
            build_drop("Quiet", 0),
            build_drop("Pine", 2),
            build_drop("Old Pine", 12),
        ],
        running: vec![old.clone()],
    };
    let build_key = |count| format!("prices:{}:1970-01-01", Uuid::from_u128(count));
    let first = [format!("new:{}", new.id), build_key(12), build_key(2)];
    assert_eq!(list_keys(&facts, &[]), first);
    let next = list_keys(&facts, &first);
    assert_eq!(next, [format!("long:90:{}", old.id)]);
    let sent = join_keys(
        &list_week_changes(facts.clone(), &build_taste(), &first),
        first.to_vec(),
    );
    assert_eq!((sent.len(), &sent[0]), (4, &next[0]));
    assert!(list_keys(&facts, &sent).is_empty());
}

#[test]
fn find_drops_each_week() {
    let build = |days| PriceDrop {
        since: DateTime::UNIX_EPOCH + Duration::days(days),
        ..build_drop("Pine", 4)
    };
    let build_facts = |days| WeekFacts {
        drops: vec![build(days)],
        ..WeekFacts::default()
    };
    let sent = list_keys(&build_facts(4), &[]);
    assert!(list_keys(&build_facts(4), &sent).is_empty());
    assert_eq!(list_keys(&build_facts(32), &sent).len(), 1);
}

#[test]
fn hide_stopped_ads() {
    let mut stopped = build_ad("Harbor Roast", 2);
    stopped.is_stopped = true;
    let mut unseen = build_ad("Mill Lane", 30);
    unseen.days_since_seen = Some(3);
    let facts = WeekFacts {
        news: vec![build_news(1, stopped.clone())],
        running: vec![unseen, stopped],
        ..WeekFacts::default()
    };
    assert!(list_keys(&facts, &[]).is_empty());
}

#[test]
fn find_long_ads() {
    for (brand, days, step) in [
        ("Harbor Roast", 29, None),
        ("Harbor Roast", 30, Some(30)),
        ("Harbor Roast", 39, Some(30)),
        ("Harbor Roast", 40, None),
        ("Harbor Roast", 66, Some(60)),
        ("Harbor Roast", 120, None),
        ("Pine", 30, None),
        ("Northbeam", 30, None),
    ] {
        let ad = build_ad(brand, days);
        let wanted = step.map(|step| format!("long:{step}:{}", ad.id));
        let facts = WeekFacts {
            running: vec![ad],
            ..WeekFacts::default()
        };
        let keys = list_keys(&facts, &[]);
        assert_eq!(keys.first(), wanted.as_ref(), "{brand} {days}");
    }
}

#[test]
fn show_closest_ad() {
    let mut close = build_ad("Harbor Roast", 3);
    close.product_types = vec!["Coffee beans".to_string()];
    let mut stopped = close.clone();
    stopped.id = Uuid::new_v4();
    stopped.is_stopped = true;
    let ads = vec![build_ad("Harbor Roast", 1), stopped, close.clone()];
    let taste = BrandTaste {
        matcher: TypeMatcher {
            known: vec!["Coffee beans".to_string()],
            ..TypeMatcher::default()
        },
        ..build_taste()
    };
    let facts = WeekFacts {
        news: build_brand_news(ads, &taste, Utc::now()),
        ..WeekFacts::default()
    };
    let changes = list_week_changes(facts, &taste, &[]);
    let [WeekChange::NewAds(new)] = changes.as_slice() else {
        panic!("There is not one change.");
    };
    assert_eq!((new.ad.id, new.count, new.is_closest), (close.id, 3, true));
}

#[test]
fn format_ad_name() {
    let mut ad = build_ad("Harbor Roast", 1);
    assert_eq!(find_ad_name(&ad).as_deref(), Some("“Coffee for two”"));
    ad.details.source = GOOGLE_SOURCE.to_string();
    assert_eq!(find_ad_name(&ad), None);
}
