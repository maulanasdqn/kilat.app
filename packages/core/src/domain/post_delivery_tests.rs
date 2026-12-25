use super::*;
use crate::domain::post::PostClaim;

fn read_now() -> DateTime<Utc> {
    "2026-12-25T20:00:00Z"
        .parse()
        .expect("The moment is not valid.")
}

fn build_post(minutes: i64, delivery: Option<Delivery>) -> Post {
    Post {
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram, PostPlace::Wordpress],
            auto_places: vec![PostPlace::Wordpress],
            goes_out_at: read_now() + Duration::minutes(minutes),
            ..PostPlan::default()
        }),
        delivery,
        ..Post::build_test()
    }
}

#[test]
fn send_only_open_posts() {
    let now = read_now();
    assert!(build_post(-1, None).can_send(now));
    assert!(!build_post(1, None).can_send(now));
    let mut post = build_post(-1, None);
    assert_eq!(post.list_hand_places(), [PostPlace::Instagram]);
    post.claims = vec![PostClaim::build("Ours do.")];
    assert!(!post.can_send(now));
    let stopped = Delivery {
        problem: Some(BlogProblem::Login),
        ..Delivery::default()
    };
    let mut post = build_post(-1, Some(stopped));
    assert!(!post.can_send(now));
    assert_eq!(post.find_send_problem(), Some(BlogProblem::Login));
    post.plan = Some(PostPlan::default());
    assert_eq!(post.find_send_problem(), None);
}

#[test]
fn wait_after_silent_site() {
    let now = read_now();
    let mut delivery = Delivery::default();
    for wait in [5, 10] {
        let taken = delivery.build_taken(now);
        assert!(build_post(-1, Some(taken.clone())).is_being_sent(now));
        delivery = taken.build_failed(BlogProblem::Silent, now);
        assert_eq!(delivery.next_at, Some(now + Duration::minutes(wait)));
        assert_eq!(delivery.problem, None);
        let post = build_post(-1, Some(delivery.clone()));
        assert!(post.is_sending(now) && !post.can_send(now) && !post.is_being_sent(now));
        assert!(post.can_send(now + Duration::minutes(wait)));
    }
    let last = delivery.build_taken(now);
    let last = last.build_failed(BlogProblem::Silent, now);
    assert_eq!(
        (last.next_at, last.problem),
        (None, Some(BlogProblem::Silent))
    );
}

#[test]
fn use_same_draft_again() {
    let saved = Delivery {
        draft_id: Some(7),
        tries: 1,
        ..Delivery::default()
    };
    let now = read_now();
    let failed = saved.build_failed(BlogProblem::Login, now);
    assert_eq!(failed.build_new().draft_id, Some(7));
    assert_eq!(failed.problem, Some(BlogProblem::Login));
    let gone = saved.build_failed(BlogProblem::Gone, now);
    assert_eq!((gone.draft_id, gone.problem), (None, None));
}

#[test]
fn stop_old_posts() {
    let now = read_now();
    assert!(!build_post(-60, None).is_too_late(now));
    assert!(build_post(-25 * 60, None).is_too_late(now));
}
