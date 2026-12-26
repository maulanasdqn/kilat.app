use serde_json::json;
use serde_json::Value;

use super::*;
use crate::api::plan_types::PostWeek;
use crate::views::publish::week_words::format_week_title;

fn build_planned(claims: usize, is_due: bool) -> Value {
    let claim = json!({ "sentence": "Ours do.", "true_sentence": null });
    json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": vec![claim; claims], "changes_left": 10, "sentence_count": 6,
        "plan": { "places": ["instagram", "tiktok"] }, "is_due": is_due,
        "plan_time": { "date": "2026-12-25", "day": "Friday", "time": "18:00", "zone_name": "New York" },
    })
}

fn read_post(value: Value) -> Post {
    serde_json::from_value(value).expect("The post is not valid.")
}

fn build_week(planned: &Value, due: &Value) -> PostWeek {
    let build_day = |date: &str, planned: &Value| json!({ "date": date, "weekday": "Friday", "planned": planned, "posted": [] });
    serde_json::from_value(json!({
        "today": "2026-12-24", "time_zone": "America/New_York", "zone_name": "New York",
        "due": due, "last_places": [], "is_first": false, "can_remind": false,
        "days": [build_day("2026-12-24", &json!([])), build_day("2026-12-25", planned)],
    }))
    .expect("The week is not valid.")
}

#[test]
fn format_places_and_time() {
    let all = PostPlace::ALL;
    assert_eq!(join_places(&all[..3]), "Instagram, Facebook and TikTok");
    assert_eq!(join_places(&all[3..6]), "LinkedIn, X and Threads");
    assert_eq!(join_places(&all[1..2]), "Facebook");
    assert_eq!(format_continue(&all[..1]), "Continue with Instagram");
    assert_eq!(format_continue(&all), "Continue with 7 places");
    let line = |is_due| format_plan_line(&read_post(build_planned(0, is_due)));
    assert_eq!(
        line(false).as_deref(),
        Some("Friday at 18:00, Instagram and TikTok")
    );
    assert_eq!(
        line(true).as_deref(),
        Some("Time to post on Instagram and TikTok")
    );
    assert_eq!(
        (format_on_day("today"), format_on_day("Friday")),
        ("today".to_string(), "on Friday".to_string())
    );
}

#[test]
fn format_length_of_words() {
    let mut post = read_post(build_planned(0, false));
    post.words.text = "a".repeat(400);
    let count = post.words.build_text().chars().count();
    let line = format!("X takes 280 letters. Your post has {count}");
    assert_eq!(format_long_words(PostPlace::X, &post), Some(line));
    assert_eq!(format_long_words(PostPlace::Threads, &post), None);
    assert_eq!(format_long_words(PostPlace::Facebook, &post), None);
}

#[test]
fn use_words_of_place() {
    let mut value = build_planned(0, false);
    value["plan"]["places"] = json!(["linkedin", "x", "threads"]);
    let words = json!({ "first_line": "Hi", "text": "Short", "last_line": "" });
    let mut post = read_post(value.clone());
    post.words.text = "a".repeat(400);
    assert!(can_shorten(&post, PostPlace::X) && !can_shorten(&post, PostPlace::Threads));
    value["place_words"] = json!([{ "place": "x", "words": words }]);
    let mut post = read_post(value);
    post.words.text = "a".repeat(400);
    assert_eq!(post.build_place_text(PostPlace::X), "Hi\n\nShort");
    assert!(!can_shorten(&post, PostPlace::X));
    let line = "Only X gets these words. LinkedIn and Threads get the long text";
    assert_eq!(
        format_other_words(&post, PostPlace::X).as_deref(),
        Some(line)
    );
    assert_eq!(format_other_words(&post, PostPlace::Threads), None);
}

#[test]
fn format_reminder_with_mail() {
    let mut post = read_post(build_planned(0, false));
    assert!(!format_reminder(&post, false).contains("email"));
    post.can_remind = true;
    assert!(format_reminder(&post, false).starts_with("At 18:00 we email you"));
    assert!(format_reminder(&post, true).starts_with("At 18:00 we remind you on this phone"));
}

#[test]
fn find_problem_of_plan() {
    let blocked = build_planned(1, false);
    let week = build_week(&json!([blocked]), &json!([build_planned(0, true)]));
    let blocked = &week.days[1].planned[0];
    assert_eq!(find_plan_problem(&week.due[0]), None);
    let problem = find_plan_problem(blocked);
    assert_eq!(problem.as_deref(), Some("Check one sentence"));
    let title = format_problem_title(blocked);
    assert_eq!(title, "This post cannot go out on Friday yet");
    assert_eq!(format_week_title(&week, 0), "2 posts this week");
    let quiet = build_week(&json!([build_planned(0, false)]), &json!([]));
    assert_eq!(format_week_title(&quiet, 0), "1 post this week");
    let late = |count| {
        let due = vec![build_planned(0, true); count];
        build_week(&json!([]), &json!(due))
    };
    assert_eq!(format_week_title(&late(1), 0), "1 post waits for you");
    assert_eq!(format_week_title(&late(2), 0), "2 posts wait for you");
    assert_eq!(format_week_title(&late(1), 1), "Nothing planned");
}

#[test]
fn format_titles_of_weeks() {
    let week = build_week(&json!([]), &json!([]));
    assert_eq!(format_week_title(&week, 0), "Your week is empty");
    assert_eq!(format_week_title(&week, 1), "Nothing planned");
    assert_eq!(format_week_title(&week, -1), "Nothing went out");
    let name = |date| format_day_name(date, ("2026-12-24", "Thursday"));
    assert_eq!(name("2026-12-24"), "Today");
    assert_eq!(name("2026-12-31"), "Thursday 31");
    assert_eq!(name("2027-01-07"), "Thursday 7");
}

#[test]
fn format_week_of_posted() {
    let build = |day: usize, places: &[&str]| {
        let mut week = build_week(&json!([]), &json!([]));
        let rows = places.iter().map(|place| {
            json!({ "place": place, "day": "today", "time": "10:00",
                "posted_at": "2026-12-24T15:00:00Z", "post": build_planned(0, false) })
        });
        let rows = Value::Array(rows.collect());
        week.days[day].posted = serde_json::from_value(rows).expect("The rows are not valid.");
        week
    };
    let today = build(0, &["instagram", "tiktok"]);
    assert_eq!(format_week_title(&today, 0), "1 post went out today");
    let other = build(1, &["instagram"]);
    assert_eq!(format_week_title(&other, 0), "1 post went out this week");
    assert_eq!(format_week_title(&other, 1), "Nothing planned");
    assert_eq!(format_week_title(&other, -1), "1 post went out");
}

fn build_blog_post(places: &Value) -> Value {
    let mut value = build_planned(0, false);
    value["plan"] = json!({ "places": places, "auto_places": ["wordpress"] });
    value
}

#[test]
fn format_plan_of_blog() {
    let post = read_post(build_blog_post(&json!(["wordpress"])));
    assert!(post.is_fully_auto());
    let line = "At 18:00 kilat posts it to WordPress. You do nothing";
    assert_eq!(format_reminder(&post, false), line);
    assert_eq!(find_plan_problem(&post), None);
    let mut both = read_post(build_blog_post(&json!(["instagram", "wordpress"])));
    assert_eq!(both.list_hand_places(), [PostPlace::Instagram]);
    assert!(!both.is_fully_auto());
    assert!(format_reminder(&both, false).contains("The post for Instagram is at the top"));
    both.is_due = true;
    let line = format_plan_line(&both);
    assert_eq!(line.as_deref(), Some("Time to post on Instagram"));
}

#[test]
fn format_stopped_plan() {
    let mut value = build_blog_post(&json!(["wordpress"]));
    value["send_problem"] = json!("login");
    let post = read_post(value);
    let line = "It did not go out to WordPress";
    assert_eq!(format_plan_line(&post).as_deref(), Some(line));
    assert_eq!(format_problem_title(&post), line);
    let label = find_plan_problem(&post);
    assert_eq!(label.as_deref(), Some("See what to do"));
}

#[test]
fn hide_closed_blog() {
    let has_blog = |places: Vec<PostPlace>| places.contains(&PostPlace::Wordpress);
    assert!(!has_blog(PostPlace::list_open(false, &[PostPlace::X])));
    assert!(has_blog(PostPlace::list_open(true, &[])));
    assert!(has_blog(PostPlace::list_open(
        false,
        &[PostPlace::Wordpress]
    )));
}
