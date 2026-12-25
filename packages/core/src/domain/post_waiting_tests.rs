use super::*;
use crate::domain::blog::BlogProblem;
use crate::domain::post::{PostClaim, PostWords};
use crate::domain::post_delivery::Delivery;
use crate::domain::post_plan::{PostPlace, PostPlan};

const NOW: &str = "2026-12-25T20:00:00Z";

fn read_moment(text: &str) -> DateTime<Utc> {
    text.parse().expect("The moment is not valid.")
}

fn build_post(first_line: &str) -> Post {
    Post {
        words: PostWords {
            first_line: first_line.to_string(),
            ..PostWords::default()
        },
        created_at: read_moment("2026-12-24T09:00:00Z"),
        ..Post::build_test()
    }
}

fn build_planned(first_line: &str, moment: &str) -> Post {
    Post {
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram],
            goes_out_at: read_moment(moment),
            time_zone: "America/New_York".to_string(),
            ..PostPlan::default()
        }),
        ..build_post(first_line)
    }
}

fn list_lines(posts: Vec<Post>) -> Vec<(PostTask, String)> {
    let rows = list_waiting_posts(posts, read_moment(NOW)).into_iter();
    rows.map(|row| (row.task, row.post.words.first_line))
        .collect()
}

#[test]
fn list_nearest_post_first() {
    let mut blocked = build_planned("Blocked", "2026-12-28T20:00:00Z");
    blocked.claims = vec![PostClaim {
        sentence: "Ours do.".to_string(),
        true_sentence: None,
        is_own: false,
        needs_link: false,
        price: None,
    }];
    let failed = Post {
        state: PostState::Failed,
        ..build_post("")
    };
    let posts = vec![
        build_post("Ready"),
        failed,
        blocked,
        build_planned("Tonight", "2026-12-26T02:00:00Z"),
        build_planned("Due", "2026-12-25T19:00:00Z"),
    ];
    let wanted = [
        (PostTask::Send, "Due"),
        (PostTask::Today, "Tonight"),
        (PostTask::Check, "Blocked"),
        (PostTask::Write, ""),
        (PostTask::Plan, "Ready"),
    ];
    let wanted = wanted.map(|(task, line)| (task, line.to_string()));
    assert_eq!(list_lines(posts), wanted);
}

#[test]
fn list_stopped_post_first() {
    let mut stopped = build_planned("Stopped", "2026-12-25T19:00:00Z");
    let plan = stopped.plan.as_mut().expect("The post has a plan.");
    plan.places = vec![PostPlace::Wordpress];
    plan.auto_places = plan.places.clone();
    stopped.delivery = Some(Delivery {
        problem: Some(BlogProblem::Silent),
        ..Delivery::default()
    });
    let older = build_planned("Older", "2026-12-24T19:00:00Z");
    let wanted = [
        (PostTask::Stopped, "Stopped".to_string()),
        (PostTask::Send, "Older".to_string()),
    ];
    assert_eq!(list_lines(vec![older, stopped]), wanted);
}

#[test]
fn hide_posts_without_task() {
    let changing = Post {
        state: PostState::Writing,
        ..build_planned("Changing", "2026-12-25T19:00:00Z")
    };
    let used = Post {
        used_at: Some(read_moment(NOW)),
        ..build_post("Used")
    };
    let old = Post {
        state: PostState::Failed,
        created_at: read_moment("2026-12-01T09:00:00Z"),
        ..build_post("")
    };
    let tomorrow = build_planned("Tomorrow", "2026-12-26T20:00:00Z");
    assert_eq!(list_lines(vec![changing, used, old, tomorrow]), []);
}
