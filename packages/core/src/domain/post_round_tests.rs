#![allow(clippy::unwrap_used)]

use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::*;

const NOW: &str = "2026-12-25T15:00:00Z";
const DUE: &str = "2026-12-25T14:00:00Z";

fn parse_moment(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn build_due_post() -> Post {
    Post {
        created_at: parse_moment("2026-12-20T09:00:00Z"),
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram, PostPlace::Facebook],
            goes_out_at: parse_moment(DUE),
            time_zone: "America/New_York".to_string(),
            is_half_day: true,
            ..PostPlan::default()
        }),
        ..Post::build_test()
    }
}

fn build_out_post() -> Post {
    let now = parse_moment(NOW);
    let first = build_due_post().build_posted(PostPlace::Instagram, now);
    first.build_posted(PostPlace::Facebook, now)
}

fn set_day(post: Post, day: PostedDay) -> Result<Post, DomainError> {
    let row = (PostPlace::Facebook, parse_moment(NOW));
    post.build_corrected((row, day), (Some(Uuid::nil()), parse_moment(NOW)))
}

#[test]
fn list_places_of_plan() {
    let old = PostedPlace::new(PostPlace::X, parse_moment("2026-12-01T10:00:00Z"));
    let mut post = build_due_post();
    post.posted.push(old);
    let first = post.build_posted(PostPlace::Instagram, parse_moment(NOW));
    let names = |post: &Post| -> Vec<PostPlace> {
        let rows = post.list_round();
        rows.into_iter().map(|row| row.place).collect()
    };
    assert_eq!(names(&first), [PostPlace::Instagram]);
    let mut plan = first.plan.clone().unwrap();
    plan.goes_out_at += Duration::hours(2);
    let later = first.build_planned(plan);
    assert_eq!(names(&later), [PostPlace::Instagram]);
    let last = later.build_posted(PostPlace::Facebook, parse_moment(NOW));
    assert_eq!(names(&last), [PostPlace::Instagram, PostPlace::Facebook]);
}

#[test]
fn set_day_of_post() {
    let turn = build_out_post().posted[1].build_turn();
    let moved = set_day(build_out_post(), PostedDay::Yesterday).unwrap();
    let row = &moved.posted[1];
    assert_eq!(row.posted_at, parse_moment("2026-12-24T15:00:00Z"));
    assert_eq!(row.build_local(parse_moment(NOW)).day, "yesterday");
    assert_eq!(row.build_turn(), turn);
    let same = set_day(build_out_post(), PostedDay::Today).unwrap();
    assert_eq!(same.posted, build_out_post().posted);
    let first = PostedDay::On {
        date: "2026-12-20".parse().unwrap(),
    };
    let first = set_day(build_out_post(), first).unwrap();
    assert_eq!(
        first.posted[1].posted_at,
        parse_moment("2026-12-20T15:00:00Z")
    );
}

#[test]
fn reject_impossible_days() {
    for date in ["2026-12-26", "2026-12-19"] {
        let date = date.parse().unwrap();
        assert!(set_day(build_out_post(), PostedDay::On { date }).is_err());
    }
    let mut auto = build_out_post();
    auto.posted[1].is_auto = true;
    assert!(set_day(auto, PostedDay::NotYet).is_err());
}

#[test]
fn open_place_again() {
    let now = parse_moment(NOW);
    let open = set_day(build_out_post(), PostedDay::NotYet).unwrap();
    let plan = open.plan.clone().unwrap();
    assert_eq!(plan.places, [PostPlace::Facebook]);
    assert_eq!(plan.goes_out_at, parse_moment(DUE));
    assert_eq!(plan.time_zone, "America/New_York");
    assert!(plan.is_half_day && open.is_due(now));
    assert_eq!((open.posted.len(), open.used_at), (1, Some(now)));
    let again = set_day(open.clone(), PostedDay::NotYet).unwrap();
    assert_eq!(again, open);
    let row = (PostPlace::Instagram, now);
    let both = open.build_corrected((row, PostedDay::NotYet), (None, now));
    let both = both.unwrap();
    assert_eq!(both.plan, {
        let plan = build_due_post().plan;
        plan.map(|plan| PostPlan {
            planned_by: Some(Uuid::nil()),
            ..plan
        })
    });
    assert_eq!((both.posted.len(), both.used_at), (0, None));
}
