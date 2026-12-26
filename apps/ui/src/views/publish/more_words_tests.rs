use serde_json::json;
use serde_json::Value;

use super::*;

const ROWS: WorkRows = WorkRows {
    carousel: WorkRow {
        is_open: true,
        price: 74,
    },
    article: WorkRow {
        is_open: true,
        price: 148,
    },
    has_prices: true,
    left: 900,
    must_pay: false,
    can_pay: true,
};

fn build_post(places: &Value, parts: &Value) -> Post {
    let mut post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6, "plan": { "places": places },
    });
    for (name, value) in parts.as_object().into_iter().flatten() {
        post[name] = value.clone();
    }
    serde_json::from_value(post).expect("The post is not valid.")
}

fn read_allowance(left: i64, stop: &Value) -> Allowance {
    let credits = json!({ "post": 9, "carousel": 74, "article": 148, "left": left, "can_pay": true, "stop": stop });
    let answer = json!({ "posts_left": 9, "monthly_posts": 9, "opens_on": "1 January", "credits": credits,
        "has_articles": true });
    serde_json::from_value(answer).expect("The answer is not valid.")
}

#[test]
fn list_other_places() {
    let post = build_post(&json!(["instagram", "x"]), &json!({}));
    let places = list_more_places(&post, false);
    assert_eq!(places.len(), PostPlace::ALL.len() - 3);
    assert!(!places.contains(&PostPlace::Instagram));
    assert!(list_more_places(&post, true).contains(&PostPlace::Wordpress));
}

#[test]
fn hide_page_without_more() {
    let all = json!([
        "instagram",
        "facebook",
        "tiktok",
        "linkedin",
        "x",
        "threads"
    ]);
    assert!(has_more_places(&build_post(&all, &json!({}))));
    let carousel = json!({ "carousel": { "state": "writing", "problem": null, "cards": [],
        "colors": [], "is_used": true, "updated_at": "2026-12-01T10:00:01Z" } });
    assert!(!has_more_places(&build_post(&all, &carousel)));
}

#[test]
fn select_first_places() {
    let open = [PostPlace::Facebook, PostPlace::X];
    let last = [PostPlace::Instagram, PostPlace::Facebook];
    let choice = MoreChoice::build_first(&open, &last);
    assert_eq!(choice.places, [PostPlace::Facebook]);
    assert!(!choice.has_carousel);
}

#[test]
fn format_yes_again() {
    let build = |step: &str, by: Value| {
        let mut post = build_post(&json!(["x"]), &json!({ "yes_step": step }));
        let plan = post.plan.as_mut().expect("The post has a plan.");
        plan.yes = serde_json::from_value(json!({ "by": by, "wish": null })).ok();
        post
    };
    let post = build("given", json!("alex@pinehill.example"));
    let wanted = "alex@pinehill.example must say yes again, because the post goes to a new place";
    let line = format_new_yes(&post, (true, true));
    assert_eq!(line.as_deref(), Some(wanted));
    assert_eq!(format_new_yes(&post, (false, true)), None);
    let free = build("free", Value::Null);
    assert_eq!(format_new_yes(&free, (true, true)), None);
    let line = format_new_yes(&free, (true, false)).unwrap_or_default();
    assert!(line.starts_with("This post needs a new yes"));
    let waits = build("waits", Value::Null);
    assert_eq!(format_new_yes(&waits, (true, false)), None);
}

#[test]
fn find_label_of_copy() {
    let build = |state: &str| {
        let carousel = json!({ "carousel": { "state": state, "problem": null, "cards": [],
            "colors": [], "is_used": true, "updated_at": "2026-12-01T10:00:01Z" } });
        find_copy_label(&build_post(&json!([]), &carousel))
    };
    assert_eq!(build("writing"), "Open the carousel of this idea");
    assert_eq!(build("failed"), "Open the new draft of this idea");
}

#[test]
fn format_one_sum() {
    let mut choice = MoreChoice::default();
    assert!(choice.is_empty());
    assert_eq!(choice.format_sum(ROWS), None);
    assert_eq!(choice.format_label(ROWS), "Choose a place");
    choice.places = vec![PostPlace::Facebook, PostPlace::X, PostPlace::Threads];
    let sum = choice.format_sum(ROWS);
    assert_eq!(sum.as_deref(), Some("3 places, 0 credits more"));
    assert_eq!(choice.format_label(ROWS), "Add 3 places");
    choice.has_article = true;
    let sum = choice.format_sum(ROWS);
    let wanted = "3 places and 1 article, 148 credits more";
    assert_eq!(sum.as_deref(), Some(wanted));
    let label = choice.format_label(ROWS);
    assert_eq!(label, "Write the article and add 3 places");
    choice.has_carousel = true;
    let sum = choice.format_sum(ROWS);
    let wanted = "3 places, 1 carousel and 1 article, 222 credits more";
    assert_eq!(sum.as_deref(), Some(wanted));
    choice.places = Vec::new();
    assert_eq!(choice.format_label(ROWS), "Make both");
    let rows = WorkRows { left: 200, ..ROWS };
    assert_eq!(choice.format_label(rows), "Get more credits");
    let rows = WorkRows {
        has_prices: false,
        ..ROWS
    };
    assert_eq!(choice.format_sum(rows), None);
}

#[test]
fn format_row_of_article() {
    let build = |name: Value| {
        let site = json!({ "is_open": true, "name": name, "is_lost": false, "planned_count": 0 });
        serde_json::from_value(site).expect("The site is not valid.")
    };
    let line = format_article_row(&build(json!("glow.example")), Some(148));
    let wanted = "A page for glow.example, 148\u{a0}credits. It goes out by itself";
    assert_eq!(line, wanted);
    let line = format_article_row(&build(Value::Null), Some(148));
    assert_eq!(line, "A page for your website, 148\u{a0}credits");
}

#[test]
fn format_row_price() {
    assert_eq!(format_row(SAME, None), "The same post");
    assert_eq!(format_row(SAME, Some(0)), "The same post, 0\u{a0}credits");
}

#[test]
fn stop_with_few_credits() {
    let post = build_post(&json!(["x"]), &json!({}));
    let allowance = read_allowance(100, &Value::Null);
    let rows = find_work_rows(&post, (Some(&allowance), true));
    assert!(rows.carousel.is_open && rows.article.is_open);
    let mut choice = MoreChoice {
        has_carousel: true,
        ..MoreChoice::default()
    };
    assert_eq!(choice.format_label(rows), "Make a carousel");
    choice.has_article = true;
    assert_eq!(choice.format_label(rows), "Get more credits");
    assert_eq!(format_left(rows).as_deref(), Some("You have 100 credits"));
    let allowance = read_allowance(900, &json!("email"));
    let rows = find_work_rows(&post, (Some(&allowance), true));
    assert!(!rows.has_open());
    let view = json!({ "article_view": { "parts": [], "minutes": 1 } });
    let article = build_post(&json!(["wordpress"]), &view);
    let allowance = read_allowance(900, &Value::Null);
    let rows = find_work_rows(&article, (Some(&allowance), true));
    assert!(!rows.has_open() && !has_more_places(&article));
}
