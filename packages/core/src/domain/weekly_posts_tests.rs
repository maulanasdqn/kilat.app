use chrono::TimeZone;
use chrono_tz::America::New_York;
use serde_json::json;

use super::*;

fn build_weekly(count: usize) -> WeeklyPosts {
    WeeklyPosts {
        workspace_id: Uuid::nil(),
        person_id: Uuid::nil(),
        is_on: true,
        count,
        places: vec![PostPlace::Instagram],
        next_monday: build_day(4),
        last: None,
    }
}

fn build_day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, day).expect("The day is wrong.")
}

fn build_moment(day: u32, hour: u32) -> DateTime<Utc> {
    let local = New_York.with_ymd_and_hms(2027, 1, day, hour, 0, 0);
    local.single().expect("The time is wrong.").to_utc()
}

#[test]
fn find_first_monday() {
    let find = |day, hour| find_next_monday(New_York, build_moment(day, hour));
    assert_eq!(find(2, 23), build_day(4));
    assert_eq!(find(3, 23), build_day(4));
    assert_eq!(find(4, 7), build_day(4));
    assert_eq!(find(4, 8), build_day(11));
    assert_eq!(find(5, 9), build_day(11));
}

#[test]
fn find_monday_turn() {
    let weekly = build_weekly(3);
    let find =
        |weekly: &WeeklyPosts, day, hour| weekly.find_turn(New_York, build_moment(day, hour));
    assert_eq!(find(&weekly, 4, 8), Some(build_day(4)));
    assert_eq!(find(&weekly, 11, 21), Some(build_day(11)));
    assert_eq!(find(&weekly, 4, 7), None);
    assert_eq!(find(&weekly, 5, 9), None);
    let next = WeeklyPosts {
        next_monday: build_next_turn(build_day(4)),
        ..weekly.clone()
    };
    assert_eq!(find(&next, 4, 9), None);
    let stopped = WeeklyPosts {
        is_on: false,
        ..weekly
    };
    assert_eq!(find(&stopped, 4, 9), None);
}

#[test]
fn count_posts_for_week() {
    let build = |waiting, left, ideas| {
        let stop = FewReason::Credits;
        let room = WeeklyRoom {
            waiting,
            left,
            stop,
            ideas,
            few: FewReason::Picture,
        };
        let end = build_weekly(3).build_end(build_day(4), room);
        (end.made, end.reason)
    };
    assert_eq!(build(0, 9, 4), (3, None));
    assert_eq!(build(0, 2, 4), (2, Some(FewReason::Credits)));
    assert_eq!(build(1, 9, 4), (2, Some(FewReason::Waiting)));
    assert_eq!(build(5, 0, 4), (0, Some(FewReason::Waiting)));
    assert_eq!(build(0, 9, 1), (1, Some(FewReason::Picture)));
    assert_eq!(build(0, 0, 4), (0, Some(FewReason::Credits)));
}

fn build_post(change_count: i64, is_planned: bool) -> Post {
    let plan = json!({ "places": ["instagram"], "goes_out_at": "2027-01-05T10:00:00Z",
        "time_zone": "America/New_York" });
    serde_json::from_value(json!({
        "id": Uuid::new_v4(), "product": {}, "language": "en", "state": "ready",
        "change_count": change_count, "plan": is_planned.then_some(plan),
        "started_at": "2027-01-01T10:00:00Z", "created_at": "2027-01-01T10:00:00Z",
    }))
    .expect("The post has a different shape.")
}

#[test]
fn count_posts_without_change() {
    let posts = [
        build_post(0, true),
        build_post(1, true),
        build_post(0, false),
    ];
    assert_eq!(count_clean_posts(&posts), 1);
}

#[test]
fn write_news_once() {
    let mut weekly = build_weekly(3);
    let build = |made, reason| WeeklyEnd {
        monday: build_day(4),
        wanted: 3,
        made,
        reason: Some(reason),
    };
    let end = build(0, FewReason::Waiting);
    assert!(weekly.is_news(&end));
    assert!(!weekly.is_news(&build(1, FewReason::Credits)));
    weekly.last = Some(end);
    assert!(!weekly.is_news(&end));
    assert!(weekly.is_news(&build(0, FewReason::TrialOver)));
    weekly.last = Some(build(1, FewReason::Waiting));
    assert!(weekly.is_news(&end));
}
