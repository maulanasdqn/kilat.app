use chrono::Duration;
use serde_json::{json, Value};

use super::*;
use crate::domain::idea_ads::AdOrigin;
use crate::domain::post_plan::PostedPlace;
use crate::domain::post_result::{ResultNumbers, SavedNumbers};

fn build_product(title: &str, rank: i32) -> Product {
    let product = json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "shopify",
        "source_url": "https://shop.example/1", "title": title, "sales_rank": rank,
        "created_at": Utc::now(), "updated_at": Utc::now(),
    });
    serde_json::from_value(product).expect("The product is not valid.")
}

fn build_ad(body: &str, days: i64) -> IdeaAd {
    let ad = json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "meta_ads",
        "source_url": "https://ads.example/1", "title": "Harbor on Google", "body": body,
        "brand": "Harbor", "days_running": days, "product_types": ["Bottles and mugs"],
        "created_at": Utc::now(),
    });
    IdeaAd {
        ad: serde_json::from_value(ad).expect("The ad is not valid."),
        origin: AdOrigin::Followed,
    }
}

fn build_post(line: &str, days: i64, product: &Value) -> Post {
    let day = Utc::now() - Duration::days(days);
    let post = json!({
        "id": Uuid::new_v4(), "product": product, "language": "en", "state": "ready",
        "words": { "first_line": line, "text": "Ours do.", "last_line": "" },
        "started_at": day, "created_at": day,
        "posted": [{ "place": "instagram", "posted_at": day }],
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

fn build_result(post: &Post, views: i64) -> PostResult {
    let posted: PostedPlace = post.posted[0].clone();
    let saved = SavedNumbers {
        post_id: post.id,
        turn: posted.build_turn(),
        numbers: ResultNumbers {
            views,
            ..ResultNumbers::default()
        },
        saved_at: Utc::now(),
    };
    PostResult {
        post: post.clone(),
        posted,
        saved: Some(saved),
    }
}

fn build_sources() -> IdeaSources {
    let names = [
        "House Blend",
        "Coffee mug",
        "Paper filters",
        "Decaf Colombia",
    ];
    let rows = names.into_iter().zip(1..);
    IdeaSources {
        products: rows.map(|(name, rank)| build_product(name, rank)).collect(),
        ..IdeaSources::default()
    }
}

fn list_keys(ideas: &[WeekIdea]) -> Vec<&str> {
    let names = ideas.iter().map(|idea| idea.key.split(':').next());
    names.flatten().collect()
}

#[test]
fn use_each_source_first() {
    let mut sources = build_sources();
    sources.products[3].details.launched_at = Some(Utc::now() - Duration::days(3));
    sources.ads = vec![build_ad("Beans six months old? Not here. Order now.", 214)];
    let ideas = sources.list_ideas(Utc::now());
    assert_eq!(list_keys(&ideas), ["product", "ad", "product", "product"]);
    let ids: Vec<Option<Uuid>> = ideas.iter().map(|idea| idea.product_id).collect();
    let wanted = [3, 1, 0, 2].map(|place: usize| Some(sources.products[place].id));
    assert_eq!(ids, wanted);
    assert_eq!(
        ideas[1].reason,
        IdeaReason::Ad {
            brand: Some("Harbor".to_string()),
            days: Some(214),
            line: "Beans six months old?".to_string(),
            is_saved: false,
            is_market: false,
        }
    );
    assert_eq!(
        ideas[2].reason,
        IdeaReason::QuietProduct {
            place: Some(1),
            angle: ProductAngle::Reason,
            last_days: None,
            is_again: false,
        }
    );
}

#[test]
fn show_removed_last() {
    let mut sources = build_sources();
    let first = sources.products[0].id;
    let mut post = build_post("Two cups", 3, &json!({ "id": first }));
    sources.ads = vec![build_ad("Fresh beans on Monday.", 90)];
    post.ad_id = Some(sources.ads[0].ad.id);
    sources.posts = vec![post];
    let removed = sources.products[1].id;
    sources.hidden = vec![format!("product:{removed}")];
    let ideas = sources.list_ideas(Utc::now());
    let ids: Vec<Option<Uuid>> = ideas.iter().map(|idea| idea.product_id).collect();
    let wanted = [2, 3, 0, 1].map(|place: usize| Some(sources.products[place].id));
    assert_eq!(ids, wanted);
    assert!(!ideas.iter().any(|idea| sources.hidden.contains(&idea.key)));
}

#[test]
fn find_old_post() {
    let mut sources = build_sources();
    let day = |line: &str, days| build_post(line, days, &json!({}));
    let questions = (0..6).map(|_| build_result(&day("Is it fresh?", 5), 2_000));
    let plain = (0..6).map(|_| build_result(&day("Our white mug", 6), 1_000));
    let old = build_result(&day("Three cups before work", 70), 4_000);
    sources.results = questions.chain(plain).chain([old.clone()]).collect();
    let ideas = sources.list_ideas(Utc::now());
    assert_eq!(list_keys(&ideas), ["lesson", "product", "post", "product"]);
    assert_eq!(ideas[2].like_id, Some(old.post.id));
    let products: Vec<Option<Uuid>> = ideas.iter().map(|idea| idea.product_id).collect();
    let is_double = |id: &&Option<Uuid>| products.iter().filter(|other| other == id).count() > 1;
    assert_eq!(products.iter().filter(is_double).count(), 0);
    let IdeaReason::BestPost { percent, .. } = ideas[2].reason else {
        panic!("The third idea is not the old post.");
    };
    assert_eq!(percent, 266);
}

#[test]
fn use_different_angles() {
    let mut sources = build_sources();
    sources.products[1].details.description = Some("A Gift for coffee people".to_string());
    sources.products[2].image_key = Some("filters.jpg".to_string());
    let ideas = sources.list_ideas(Utc::now());
    let angles: Vec<Option<ProductAngle>> = ideas
        .iter()
        .map(|idea| match idea.reason {
            IdeaReason::QuietProduct { angle, .. } => Some(angle),
            _ => None,
        })
        .collect();
    let wanted = [
        ProductAngle::Reason,
        ProductAngle::Use,
        ProductAngle::Gift,
        ProductAngle::Question,
    ];
    assert_eq!(angles, wanted.map(Some));
    let first = sources.products[2].id;
    assert_eq!(ideas[0].product_id, Some(first));
}

#[test]
fn find_carousel_idea() {
    let mut sources = build_sources();
    let build = |views| build_result(&build_post("Our white mug", 5, &json!({})), views);
    let mut results: Vec<PostResult> = (0..12)
        .map(|place| build(1_000 + place / 6 * 2_000))
        .collect();
    let now = Utc::now();
    let carousel = json!({ "state": "ready", "cards": [{ "large": "Two cups", "color": "" }],
        "is_used": true, "started_at": now, "updated_at": now });
    for row in &mut results[6..] {
        row.post.carousel = serde_json::from_value(carousel.clone()).ok();
    }
    sources.results = results;
    let ideas = sources.list_ideas(now);
    assert!(ideas[0].is_carousel());
    let idea = ideas[0].build_batch_idea(None);
    assert_eq!(
        (idea.title.as_str(), idea.has_cards),
        ("Make a carousel about your brand", true)
    );
    let ready = sources.list_ready_ideas(now);
    assert_eq!(ready.len(), ideas.len());
    assert!(!ready.iter().any(WeekIdea::is_carousel));
}
