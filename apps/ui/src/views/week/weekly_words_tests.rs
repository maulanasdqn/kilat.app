use serde_json::json;

use super::*;

fn build_weekly(is_on: bool, day: &str) -> WeeklyPosts {
    let next = json!({ "date": "2027-01-04", "day": day, "time": "08:00", "zone_name": "Berlin" });
    serde_json::from_value(json!({
        "is_on": is_on, "count": 3, "most": 4, "places": ["instagram"], "next": next,
        "post_credits": 30, "posts_left": 9, "can_add": true,
        "opens_at": "2027-01-25T10:00:00Z", "ideas": 4, "stop": null, "can_remind": true,
        "clean_posts": 4, "clean_wanted": 10, "last": null,
    }))
    .expect("The answer has a different shape.")
}

#[test]
fn format_ideas_left() {
    let format = |ideas, can_follow| {
        let mut weekly = build_weekly(false, "Monday");
        weekly.idea_next.ideas = ideas;
        weekly.idea_next.can_follow = can_follow;
        format_few_ideas(3, &weekly)
    };
    assert_eq!(format(3, true), None);
    let one = "kilat has ideas for 1 post now. Follow a brand to get more";
    assert_eq!(format(1, true).as_deref(), Some(one));
    let none = "kilat has no ideas for you now. Follow a brand to get more";
    assert_eq!(format(0, true).as_deref(), Some(none));
    let own = "kilat has ideas for 1 post now. You can add your own idea";
    assert_eq!(format(1, false).as_deref(), Some(own));
}

#[test]
fn format_next_day() {
    assert_eq!(format_detail(&build_weekly(false, "Monday")), FIRST_DETAIL);
    let detail = format_detail(&build_weekly(true, "January 4"));
    assert!(detail.starts_with("The next ones are ready on January 4."));
    assert_eq!(format_start(&build_weekly(false, "today")), "Start today");
    assert_eq!(
        format_start(&build_weekly(false, "tomorrow")),
        "Start on Monday"
    );
    let (title, line) = format_line(&build_weekly(true, "tomorrow"));
    assert_eq!(title, "kilat makes 3 posts each week");
    assert_eq!(line, "The next ones are ready tomorrow");
}

#[test]
fn format_week_cost() {
    assert_eq!(
        format_limit(3, Some(30)),
        "Never more than 90 credits a week"
    );
    assert_eq!(format_limit(1, None), "Never more than this in a week");
    assert_eq!(format_room(3, 3), None);
    let line = format_room(3, 1).expect("The line is missing.");
    assert!(line.starts_with("You have credits for 1 post now"));
}

#[test]
fn format_day_of_credits() {
    let mut weekly = build_weekly(true, "Monday");
    assert_eq!(format_credit_day(&weekly), None);
    weekly.next_credits.can_add = false;
    let line = format_credit_day(&weekly).expect("The line is missing.");
    assert!(line.starts_with("New credits come on January 25"));
    weekly.next_credits.has_open_bill = true;
    let line = format_credit_day(&weekly).expect("The line is missing.");
    assert_eq!(line, "New credits come after your payment");
    weekly.post_credits = None;
    assert_eq!(format_credit_day(&weekly), None);
}

#[test]
fn hide_solved_picture_line() {
    let mut weekly = build_weekly(true, "Monday");
    weekly.last = Some(WeeklyEnd {
        wanted: 3,
        made: 0,
        reason: Some(FewReason::Picture),
    });
    assert_eq!(weekly.find_last(), None);
    weekly.idea_next.must_add_picture = true;
    let line = weekly.find_last().and_then(format_last);
    let wanted = "kilat made no posts this week. Your posts wait for a picture";
    assert_eq!(line.as_deref(), Some(wanted));
}

#[test]
fn format_few_posts() {
    let build = |made, reason| {
        format_last(WeeklyEnd {
            wanted: 3,
            made,
            reason,
        })
    };
    assert_eq!(build(3, None), None);
    assert_eq!(
        build(2, Some(FewReason::Credits)).as_deref(),
        Some("kilat made 2 of 3 posts this week. Your credits were low")
    );
    let line = build(0, Some(FewReason::Waiting));
    let wanted = "kilat made no posts this week. Your posts from before still wait for you";
    assert_eq!(line.as_deref(), Some(wanted));
}

#[test]
fn count_clean_posts() {
    let mut weekly = build_weekly(true, "Monday");
    assert!(format_closed_detail(&weekly).ends_with("You have 4"));
    weekly.clean_posts = 10;
    assert!(format_closed_detail(&weekly).ends_with("kilat cannot do this yet"));
}

#[test]
fn format_stopped_weeks() {
    let mut weekly = build_weekly(true, "January 4");
    assert_eq!(
        format_started(&weekly),
        "Started. Your first 3 posts are ready on January 4"
    );
    weekly.count = 1;
    assert!(format_started(&weekly).contains("Your first post is ready"));
    weekly.stop = Some(WriteStop::TrialOver);
    let wanted = "Your trial is over, so kilat makes no posts";
    assert_eq!(format_detail(&weekly), wanted);
    assert_eq!(format_line(&weekly).1, wanted);
}
