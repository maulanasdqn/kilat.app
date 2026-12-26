use super::*;
use crate::domain::post_yes::tests::{build_asked, read_moment};

fn build_row(workspace_id: Uuid, moment: &str) -> YesNews {
    let post = build_asked();
    YesNews {
        owned: OwnedPost { workspace_id, post },
        yes_step_at: read_moment(moment),
    }
}

#[test]
fn send_asks_together() {
    let (quiet, busy) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let rows = vec![
        build_row(quiet, "2026-12-26T09:40:00Z"),
        build_row(quiet, "2026-12-26T09:49:00Z"),
        build_row(busy, "2026-12-26T09:30:00Z"),
        build_row(busy, "2026-12-26T09:59:00Z"),
    ];
    let load = |now| list_ready_news(rows.clone(), read_moment(now));
    let first = load("2026-12-26T10:00:00Z");
    let brands = || first.keys().map(|key| key.workspace_id);
    assert_eq!(brands().collect::<Vec<_>>(), [quiet]);
    assert_eq!(first.values().next().map(Vec::len), Some(2));
    assert_eq!(load("2026-12-26T10:30:00Z").len(), 2);
    assert_eq!(load("2026-12-28T18:00:00Z").len(), 0);
}

#[test]
fn send_answers_to_planner() {
    let person = Uuid::from_u128(7);
    let mut row = build_row(Uuid::from_u128(1), "2026-12-26T09:00:00Z");
    let mut post = row.owned.post.build_given(None);
    let plan = post.plan.as_mut().expect("The post has a plan.");
    plan.planned_by = Some(person);
    row.owned.post = post;
    let found = list_ready_news(vec![row], read_moment("2026-12-26T10:00:00Z"));
    let key = found.keys().next().expect("There is one email.");
    assert_eq!((key.step, key.person_id), (YesStep::Given, Some(person)));
}
