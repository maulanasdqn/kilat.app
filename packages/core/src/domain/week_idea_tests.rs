use chrono::Duration;
use serde_json::{json, Value};

use super::*;
use crate::domain::idea_sources::find_ad_line;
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
        is_saved: false,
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
        }
    );
    assert_eq!(
        ideas[2].reason,
        IdeaReason::QuietProduct {
            place: Some(1),
            angle: ProductAngle::Reason,
        }
    );
}

#[test]
fn hide_used_and_removed() {
    let mut sources = build_sources();
    let first = sources.products[0].id;
    let mut post = build_post("Two cups", 3, &json!({ "id": first }));
    sources.ads = vec![build_ad("Fresh beans on Monday.", 90)];
    post.ad_id = Some(sources.ads[0].ad.id);
    sources.posts = vec![post];
    sources.hidden = vec![format!("product:{}", sources.products[1].id)];
    let ideas = sources.list_ideas(Utc::now());
    let ids: Vec<Option<Uuid>> = ideas.iter().map(|idea| idea.product_id).collect();
    let wanted = [2, 3].map(|place: usize| Some(sources.products[place].id));
    assert_eq!(ids, wanted);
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
fn write_about_an_app() {
    let mut sources = IdeaSources {
        ads: vec![build_ad("One price. No surprise.", 40)],
        ..IdeaSources::default()
    };
    assert_eq!(sources.list_ideas(Utc::now()), Vec::new());
    sources.subject = Some(PostProduct {
        title: "A private budget app".to_string(),
        ..PostProduct::default()
    });
    let ideas = sources.list_ideas(Utc::now());
    assert_eq!(list_keys(&ideas), ["ad", "subject"]);
    assert!(ideas.iter().all(|idea| idea.product_id.is_none()));
    sources.posts = vec![build_post("One small app", 5, &json!({}))];
    assert_eq!(list_keys(&sources.list_ideas(Utc::now())), ["ad"]);
}

#[test]
fn build_empty_list() {
    let mut sources = build_sources();
    let rows = sources.products.iter();
    let posts = rows.map(|product| build_post("Fresh", 2, &json!({ "id": product.id })));
    sources.posts = posts.collect();
    assert_eq!(sources.list_ideas(Utc::now()), Vec::new());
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
fn find_line_of_ad() {
    let mut row = build_ad("Fresh beans. Order now.", 90);
    assert_eq!(find_ad_line(&row.ad), "Fresh beans");
    row.ad.details.title = "Your beans are old".to_string();
    assert_eq!(find_ad_line(&row.ad), "Your beans are old");
}
