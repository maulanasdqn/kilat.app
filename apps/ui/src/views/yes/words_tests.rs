use serde_json::json;

use super::*;

fn build_post(yes_step: &str, is_missed: bool) -> Post {
    serde_json::from_value(json!({
        "id": "a1", "product": { "id": null, "title": "House Blend", "price": null, "currency": "", "image_url": null, "image_key": null }, "state": "ready", "problem": null,
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" }, "claims": [],
        "used_at": null, "changes_left": 1, "sentence_count": 1,
        "plan": { "places": ["instagram"], "yes": { "given": null, "wish": { "text": "No price" } } },
        "plan_time": { "date": "2026-12-28", "day": "tomorrow", "time": "18:00", "zone_name": "New York" },
        "yes_step": yes_step, "is_missed": is_missed, "yes_key": "k1",
    }))
    .expect("The post is correct.")
}

const ROBIN: &str = "robin@example.com";

fn build_row(post: Post, maker: Option<&str>) -> AskedPost {
    let maker = maker.map(String::from);
    AskedPost {
        post,
        planner: maker.clone(),
        maker,
        is_yours: false,
        is_own: false,
        answer_to: None,
    }
}

#[test]
fn write_state_of_post() {
    let find_state = |step, is_owner| format_yes_state(&build_post(step, false), is_owner);
    let waits = find_state("waits", true);
    assert_eq!(waits.as_deref(), Some("Waits for your yes"));
    let waits = find_state("waits", false);
    assert_eq!(waits.as_deref(), Some("Waits for a yes"));
    assert_eq!(
        find_state("change", false).as_deref(),
        Some("The owner asks for a change")
    );
    assert_eq!(find_state("given", false), None);
    let missed = build_post("waits", true);
    assert_eq!(
        format_yes_state(&missed, true).as_deref(),
        Some("It got no yes in time")
    );
}

#[test]
fn read_wish_of_owner() {
    assert_eq!(
        build_post("change", false).find_wish().as_deref(),
        Some("No price")
    );
    assert_eq!(build_post("waits", false).find_wish(), None);
}

#[test]
fn write_lines_of_plan() {
    let post = build_post("waits", false);
    assert_eq!(
        format_held_line(&post).as_deref(),
        Some("Waits for a yes. Instagram, tomorrow 18:00")
    );
    assert_eq!(format_deadline(&post), "No yes before tomorrow at 18:00?");
    assert_eq!(
        format_yes_line(&post),
        "You said yes: Instagram, tomorrow 18:00"
    );
    let row = build_row(post, Some(ROBIN));
    let line = format!("{ROBIN} posts it tomorrow at 18:00");
    assert_eq!(format_yes_end(&row), line);
    let mut row = AskedPost {
        planner: None,
        ..row
    };
    row.post.can_remind = true;
    assert_eq!(
        format_yes_end(&row),
        "The owner gets a reminder tomorrow at 18:00"
    );
    assert_eq!(format_held_line(&build_post("free", false)), None);
}

#[test]
fn write_end_of_list() {
    assert_eq!(format_asked_end(0, 0), "No post waits for your yes");
    assert_eq!(format_asked_end(1, 0), "You said yes to 1 post");
    assert_eq!(format_asked_end(3, 0), "You said yes to all posts");
    assert_eq!(format_asked_end(1, 1), "You read all posts");
}

#[test]
fn write_words_with_guest() {
    let mut post = build_post("change", false);
    let yes = post.plan.as_mut().and_then(|plan| plan.yes.as_mut());
    yes.expect("The post has a yes.").by = Some("alex@example.com".to_string());
    let line = "alex@example.com asks for a change";
    assert_eq!(format_change(&post, true), line);
    assert_eq!(format_change(&post, false), line);
    let people = ["nora@example.com", "alex@example.com", "kim@example.com"];
    let people = people.map(String::from);
    let line = format_owner_line(&people[..2], true);
    assert!(line.starts_with("nora@example.com and alex@example.com get an email"));
    let line = format_owner_line(&people, true);
    assert!(line.starts_with("nora@example.com and 2 others get an email"));
}

#[test]
fn write_end_of_link() {
    assert_eq!(format_again(1), "Read the post that waits");
    assert_eq!(format_left_posts(0), "You can close this page");
    assert_eq!(format_left_posts(2), "2 more posts wait for your yes");
    let row = build_row(build_post("given", false), Some(ROBIN));
    let line = format!("{ROBIN} posts it tomorrow at 18:00");
    assert_eq!(format_link_end(&row), line);
    let row = build_row(build_post("given", false), None);
    assert_eq!(
        format_link_end(&row),
        "The owner posts it tomorrow at 18:00"
    );
}

#[test]
fn write_name_of_owner() {
    let row = AskedPost {
        answer_to: Some("ana@example.com".to_string()),
        ..build_row(build_post("waits", false), None)
    };
    assert_eq!(format_made_line(&row), None);
    assert!(format_wish_line(&row).starts_with("We send it to ana@example.com."));
}

#[test]
fn write_name_of_changer() {
    let row = build_row(build_post("waits", false), Some(ROBIN));
    let line = format!("{ROBIN} made it");
    assert_eq!(format_made_line(&row), Some(line));
    let row = AskedPost {
        planner: Some("nora@example.com".to_string()),
        is_yours: true,
        ..row
    };
    let line = format!("{ROBIN} changed your post");
    assert_eq!(format_made_line(&row), Some(line));
    assert!(format_wish_line(&row).starts_with(&format!("We send it to {ROBIN}.")));
    assert_eq!(format_yes_end(&row), "You post it tomorrow at 18:00");
    let row = AskedPost {
        is_yours: false,
        ..row
    };
    let line = format!("{ROBIN} changed this post");
    assert_eq!(format_made_line(&row), Some(line));
}

#[test]
fn write_own_name() {
    let own = AskedPost {
        is_yours: true,
        is_own: true,
        ..build_row(build_post("waits", false), Some(ROBIN))
    };
    assert_eq!(format_made_line(&own).as_deref(), Some("You made it"));
    let changed = AskedPost {
        planner: Some("nora@example.com".to_string()),
        ..own
    };
    let line = format_made_line(&changed);
    assert_eq!(line.as_deref(), Some("You changed it"));
}

#[test]
fn write_state_with_claim() {
    let mut post = build_post("waits", false);
    let claim = json!({ "sentence": "Roasted today", "reason": "no_source" });
    post.claims = serde_json::from_value(json!([claim])).expect("The claim is correct.");
    for is_owner in [true, false] {
        let state = format_yes_state(&post, is_owner);
        assert_eq!(state.as_deref(), Some("This post needs you first"));
    }
    let late = build_post("waits", true);
    assert!(format_planned_line(&late).starts_with("Planned for Instagram"));
}

#[test]
fn write_name_of_article() {
    let mut post = build_post("waits", false);
    assert_eq!(post.get_noun(), "post");
    post.article.view = Some(crate::api::article_types::ArticleView::default());
    let line = format_wish_line(&build_row(post, Some(ROBIN)));
    assert!(line.ends_with("The article does not go out before you say yes"));
}
