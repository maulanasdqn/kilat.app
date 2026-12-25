use super::*;
use crate::domain::post_plan::{PostPlace, PostPlan};

const NOW: &str = "2026-12-25T20:00:00Z";
const ZONE: Tz = Tz::America__New_York;

fn read_moment(text: &str) -> DateTime<Utc> {
    text.parse().expect("The moment is not valid.")
}

fn build_planned(moment: &str) -> Post {
    Post {
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram],
            goes_out_at: read_moment(moment),
            time_zone: ZONE.name().to_string(),
            ..PostPlan::default()
        }),
        ..Post::build_test()
    }
}

fn list_moments(posts: &[Post]) -> Vec<String> {
    let found = list_new_moments(posts, (ZONE, read_moment(NOW)));
    let moments = found
        .iter()
        .map(|(_, moment)| moment.with_timezone(&ZONE).format("%m-%d %H:%M"));
    moments.map(|moment| moment.to_string()).collect()
}

#[test]
fn use_free_days() {
    let posts = [
        build_planned("2026-12-08T23:00:00Z"),
        build_planned("2026-12-05T23:00:40Z"),
        build_planned("2026-12-07T15:30:00Z"),
        build_planned("2026-12-27T14:00:00Z"),
        build_planned("2026-12-25T18:00:00Z"),
    ];
    assert_eq!(
        list_moments(&posts),
        ["12-26 18:00", "12-28 18:00", "12-29 18:00"]
    );
    let found = list_new_moments(&posts, (ZONE, read_moment(NOW)));
    let ids: Vec<Uuid> = found.iter().map(|(post, _)| post.id).collect();
    assert_eq!(ids, [posts[1].id, posts[2].id, posts[0].id]);
    assert_eq!(list_moments(&posts[3..]), Vec::<String>::new());
}

#[test]
fn find_late_after_day() {
    let now = read_moment(NOW);
    assert!(build_planned("2026-12-24T19:59:00Z").is_day_over(now));
    assert!(!build_planned("2026-12-24T20:01:00Z").is_day_over(now));
    let posted = Post {
        plan: None,
        ..build_planned("2026-12-05T23:00:00Z")
    };
    assert!(!posted.is_day_over(now));
}

#[test]
fn wait_for_quiet_week() {
    let now = read_moment(NOW);
    let late = [
        build_planned("2026-12-05T23:00:00Z"),
        build_planned("2026-12-17T23:00:00Z"),
    ];
    assert!(is_quiet_week(&late, (None, now)));
    assert!(is_quiet_week(&late, (Some(now - Duration::days(7)), now)));
    assert!(!is_quiet_week(&late, (Some(now - Duration::days(6)), now)));
    let new = [build_planned("2026-12-19T23:00:00Z")];
    assert!(!is_quiet_week(&new, (None, now)));
    assert!(!is_quiet_week(&[], (None, now)));
}
