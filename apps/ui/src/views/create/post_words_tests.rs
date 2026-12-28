use serde_json::json;

use super::*;

fn build_post(claims: usize, state: &str) -> Post {
    let claim = json!({ "sentence": "Ours do.", "true_sentence": null });
    serde_json::from_value(json!({
        "id": "p1", "state": state, "problem": null, "used_at": null,
        "product": { "id": "p2", "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "", "text": "", "last_line": "" },
        "claims": vec![claim; claims], "changes_left": 10, "sentence_count": 6,
    }))
    .expect("The post is not valid.")
}

#[test]
fn format_state_of_post() {
    assert_eq!(format_post_state(&build_post(0, "ready")), "Ready to use");
    let one = build_post(1, "ready");
    assert_eq!(format_post_state(&one), "One sentence needs you");
    let two = build_post(2, "ready");
    assert_eq!(format_post_state(&two), "2 sentences need you");
    let mut failed = build_post(0, "failed");
    assert_eq!(format_post_state(&failed), "kilat could not write it");
    assert_eq!(format_post_title(&failed), "House Blend");
    let mut sold_out = failed.clone();
    sold_out.product.is_sold_out = true;
    assert_eq!(format_post_state(&sold_out), "Sold out in your shop");
    failed.article.theme = Some("Say when the beans were roasted".to_string());
    assert_eq!(
        format_post_title(&failed),
        "Say when the beans were roasted"
    );
}

#[test]
fn count_other_sentences() {
    let line = |claims| format_other_sentences(&build_post(claims, "ready"));
    let some = "The other 5 sentences match your site";
    assert_eq!(line(1).as_deref(), Some(some));
    let last = "The other sentence matches your site";
    assert_eq!(line(5).as_deref(), Some(last));
    assert_eq!(line(6), None);
}

#[test]
fn format_posts_left() {
    let allowance = |posts_left| Allowance {
        has_articles: false,
        posts_left,
        monthly_posts: 100,
        opens_on: "2027-01-01".to_string(),
        is_closed: false,
        credits: None,
    };
    let some = "96 posts left this month";
    assert_eq!(format_allowance(&allowance(96)), some);
    let priced = Allowance {
        credits: Some(CreditLine {
            article: 148,
            carousel: 74,
            post: 74,
            left: 148,
            can_pay: true,
            stop: None,
        }),
        ..allowance(2)
    };
    let line = "148 credits left, about 2 posts";
    assert_eq!(format_allowance(&priced), line);
    let label = format_priced_label("Write my post", Some(&priced));
    assert_eq!(label, "Write my post, 74 credits");
    let plain = format_priced_label("Write my post", Some(&allowance(2)));
    assert_eq!(plain, "Write my post");
    let closed = Allowance {
        is_closed: true,
        ..allowance(95)
    };
    let line = "kilat cannot write new posts now. Your 95 posts stay yours";
    assert_eq!(format_allowance(&closed), line);
    let none = format_allowance(&allowance(0));
    assert!(none.starts_with("No posts are left this month. New posts start on"));
}

#[test]
fn format_each_stop() {
    let line = |stop| CreditLine {
        article: 148,
        carousel: 74,
        post: 74,
        left: 8,
        can_pay: true,
        stop: Some(stop),
    };
    let format = |stop| format_write_stop(&line(stop)).unwrap_or_default();
    let title = "This post needs 74 credits. You have 8";
    assert_eq!(format(WriteStop::Credits), title);
    assert_eq!(format(WriteStop::TrialOver), "Your trial ended");
    assert_eq!(format(WriteStop::PlanOver), "Your plan ended");
    let email = "Confirm your email to write more posts";
    assert_eq!(format(WriteStop::Email), email);
}

#[test]
fn format_returned_credits() {
    let allowance = serde_json::json!({ "posts_left": 2, "monthly_posts": 5, "opens_on": "2027-01-01",
        "credits": { "post": 74, "carousel": 74, "article": 148, "left": 900, "can_pay": true } });
    let allowance = serde_json::from_value(allowance).expect("The allowance is not valid.");
    let line = format_no_cost(Some(&allowance), WriteKind::Post);
    assert_eq!(line, "You got your 74 credits back");
    let line = format_no_cost(Some(&allowance), WriteKind::Article);
    assert_eq!(line, "You got your 148 credits back");
    assert_eq!(
        format_no_cost(None, WriteKind::Post),
        "This post does not count"
    );
}
