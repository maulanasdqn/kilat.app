use serde_json::json;

use super::*;
use crate::domain::buyer_question::BuyerQuestion;
use crate::domain::idea_ads::{AdOrigin, IdeaAd};

const WEEKS: i64 = 12;
const WANTED: usize = 3;

fn build_ad(place: usize) -> IdeaAd {
    let ad = json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "meta_ads",
        "source_url": "https://ads.example/1", "title": format!("Old Pine {place}"),
        "brand": format!("Pine {place}"), "days_running": 90 - place, "created_at": Utc::now(),
        "product_types": ["Coffee beans"],
    });
    IdeaAd {
        ad: serde_json::from_value(ad).expect("The ad is not valid."),
        origin: AdOrigin::Market,
    }
}

fn build_question(text: &&str) -> BuyerQuestion {
    let question = json!({
        "id": Uuid::new_v4(), "word": "coffee", "country": "US", "text": text,
        "places": [], "seen_at": Utc::now(),
    });
    serde_json::from_value(question).expect("The question is not valid.")
}

pub(in crate::domain) fn build_service() -> IdeaSources {
    IdeaSources {
        subject: Some(PostProduct {
            title: "A private budget app".to_string(),
            ..PostProduct::default()
        }),
        ..IdeaSources::default()
    }
}

pub(in crate::domain) fn build_world(ads: usize, questions: &[&str]) -> IdeaSources {
    IdeaSources {
        ads: (0..ads).map(build_ad).collect(),
        questions: questions.iter().map(build_question).collect(),
        ..build_service()
    }
}

fn build_shop(count: usize) -> IdeaSources {
    let build = |place| {
        let product = json!({
            "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "shopify",
            "source_url": "https://shop.example/1", "title": format!("Coffee beans {place}"),
            "created_at": Utc::now(), "updated_at": Utc::now(),
        });
        serde_json::from_value(product).expect("The product is not valid.")
    };
    IdeaSources {
        products: (0..count).map(build).collect(),
        ..build_world(20, &[])
    }
}

pub(in crate::domain) fn write_ideas(
    sources: &mut IdeaSources,
    (ideas, now): (&[WeekIdea], DateTime<Utc>),
) {
    for idea in ideas {
        let batch = idea.build_batch_idea(None);
        let mut questions = sources.questions.iter();
        let question = questions.find(|row| Some(row.id) == idea.question_id);
        let post = json!({
            "id": Uuid::new_v4(), "product": { "id": idea.product_id }, "language": "en",
            "words": { "first_line": batch.title, "text": "Ours do.", "last_line": "" },
            "ad_id": idea.ad_id, "question_id": idea.question_id, "angle": batch.angle,
            "theme": question.map(|row| row.text.clone()).or(batch.theme),
            "state": "ready", "started_at": now, "created_at": now,
        });
        let post = serde_json::from_value(post).expect("The post is not valid.");
        sources.posts.push(post);
    }
}

fn validate_weeks(mut sources: IdeaSources) {
    for week in 0..WEEKS {
        let now = Utc::now() + Duration::weeks(week);
        let mut ideas = sources.list_ideas(now);
        assert!(ideas.len() >= WANTED, "Week {week}: {}", ideas.len());
        ideas.truncate(WANTED);
        write_ideas(&mut sources, (&ideas, now));
    }
    let posts = &sources.posts;
    assert_eq!(posts.len(), 36);
    for (place, post) in posts.iter().enumerate() {
        let since = post.created_at - Duration::days(REST_DAYS);
        let is_same = |old: &&Post| {
            let is_angle = post.angle.is_some() && old.angle == post.angle;
            let is_ad = post.ad_id.is_some() && old.ad_id == post.ad_id;
            (is_angle && old.product.id == post.product.id) || is_ad
        };
        let mut before = posts[..place].iter().filter(|old| old.created_at > since);
        let old = before.find(is_same);
        assert!(old.is_none(), "{:?}", post.words.first_line);
    }
}

#[test]
fn list_twelve_weeks() {
    validate_weeks(build_world(20, &[]));
    validate_weeks(build_shop(1));
    validate_weeks(build_shop(4));
}

#[test]
fn show_old_product_again() {
    let mut sources = build_shop(1);
    sources.ads = Vec::new();
    let start = Utc::now();
    let ideas = sources.list_ideas(start);
    assert_eq!(ideas.len(), 1);
    write_ideas(&mut sources, (&ideas, start));
    let ideas = sources.list_ideas(start + Duration::days(35));
    let build = |angle, last_days, is_again| IdeaReason::QuietProduct {
        place: None,
        angle,
        last_days: Some(last_days),
        is_again,
    };
    assert_eq!(ideas[0].reason, build(ProductAngle::Use, 35, false));
    let keys = ANGLES[1..].iter().map(|angle| angle.build_key("x"));
    let start_key = build_start(&sources.products[0]);
    let keys = keys.map(|key| key.replacen('x', &start_key, 1));
    sources.hidden = keys.collect();
    assert_eq!(sources.list_ideas(start + Duration::days(35)), Vec::new());
    let ideas = sources.list_ideas(start + Duration::days(61));
    assert_eq!(ideas[0].reason, build(ProductAngle::Reason, 61, true));
}

fn build_back_shop(back_days: i64, is_sold_out: bool) -> IdeaSources {
    let back_at = Utc::now() - Duration::days(back_days);
    let product = json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "shopify",
        "source_url": "https://shop.example/house", "title": "House Blend",
        "is_sold_out": is_sold_out, "back": { "sold_days": 12, "at": back_at },
        "created_at": Utc::now(), "updated_at": Utc::now(),
    });
    IdeaSources {
        products: vec![serde_json::from_value(product).expect("The product is not valid.")],
        ..IdeaSources::default()
    }
}

#[test]
fn list_back_products() {
    let ideas = build_back_shop(2, false).list_back_products(Utc::now());
    assert_eq!(ideas.len(), 1);
    assert!(matches!(
        ideas[0].reason,
        IdeaReason::BackInStock { sold_days: 12, .. }
    ));
    assert!(ideas[0].key.contains(":back:"));
}

#[test]
fn find_no_back_idea() {
    assert!(build_back_shop(20, false)
        .list_back_products(Utc::now())
        .is_empty());
    assert!(build_back_shop(2, true)
        .list_back_products(Utc::now())
        .is_empty());
}
