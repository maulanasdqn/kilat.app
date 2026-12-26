use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use super::*;

fn build_ad(brand: &str, body: &str, origin: AdOrigin) -> IdeaAd {
    let ad = json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "meta_ads",
        "source_url": "https://ads.example/1", "title": format!("{brand} on Google"),
        "body": body, "brand": brand, "days_running": 61, "created_at": Utc::now(),
    });
    IdeaAd {
        ad: serde_json::from_value(ad).expect("The ad is not valid."),
        origin,
    }
}

#[test]
fn find_line_of_ad() {
    let mut row = build_ad("Harbor", "Fresh beans. Order now.", AdOrigin::Saved);
    assert_eq!(find_ad_line(&row.ad), "Fresh beans");
    row.ad.details.title = "Your beans are old".to_string();
    assert_eq!(find_ad_line(&row.ad), "Your beans are old");
}

#[test]
fn sort_market_ads_last() {
    let rows = [
        ("Old Pine", "One", AdOrigin::Market),
        ("Old Pine", "Two", AdOrigin::Market),
        ("Elm", "Three", AdOrigin::Market),
        ("Harbor", "Four", AdOrigin::Followed),
    ];
    let build = |(brand, body, origin)| build_ad(brand, body, origin);
    let sources = IdeaSources {
        ads: rows.into_iter().map(build).collect(),
        ..IdeaSources::default()
    };
    let ideas = sources.list_ad_ideas(Utc::now()).into_iter();
    let found = ideas.map(|idea| match idea.reason {
        IdeaReason::Ad {
            line, is_market, ..
        } => (line, is_market),
        reason => panic!("This idea is not an ad: {reason:?}"),
    });
    let found: Vec<(String, bool)> = found.collect();
    let wanted = [
        ("Four", false),
        ("One", true),
        ("Three", true),
        ("Two", true),
    ];
    let wanted = wanted.map(|(line, is_market)| (line.to_string(), is_market));
    assert_eq!(found, wanted);
}
