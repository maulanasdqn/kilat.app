use super::*;
use crate::domain::post_plan::PostPlan;

fn read_moment(text: &str) -> DateTime<Utc> {
    text.parse().expect("The moment is a date.")
}

fn build_asked() -> Post {
    let plan = PostPlan {
        places: vec![PostPlace::Instagram, PostPlace::Facebook],
        goes_out_at: read_moment("2026-12-28T18:00:00Z"),
        time_zone: "UTC".into(),
        yes: Some(PlanYes::default()),
        ..PostPlan::default()
    };
    let mut post = Post::build_test();
    post.words.first_line = "Fresh beans".into();
    post.plan = Some(plan);
    post
}

fn build_row(workspace_id: Uuid, moment: &str) -> YesNews {
    let post = build_asked();
    YesNews {
        owned: OwnedPost { workspace_id, post },
        yes_step_at: read_moment(moment),
    }
}

#[test]
fn wait_for_the_yes() {
    let post = build_asked();
    let late = read_moment("2026-12-28T19:00:00Z");
    assert_eq!(post.find_yes_step(), YesStep::Waits);
    assert!(post.is_held() && !post.is_due(late));
    assert!(post.validate_yes().is_err());
    let given = post.build_given(None);
    assert_eq!(given.find_yes_step(), YesStep::Given);
    assert!(given.is_due(late) && given.validate_yes().is_ok());
}

#[test]
fn wait_again_after_change() {
    let given = build_asked().build_given(None);
    let mut words = given.clone();
    words.words.text = "New words".into();
    assert_eq!(words.find_yes_step(), YesStep::Waits);
    let mut picture = given.clone();
    picture.product.image_key = Some("other.png".into());
    assert_eq!(picture.find_yes_step(), YesStep::Waits);
    let mut places = given.clone();
    let plan = places.plan.as_mut().expect("The post has a plan.");
    plan.places.push(PostPlace::Tiktok);
    assert_eq!(places.find_yes_step(), YesStep::Waits);
}

#[test]
fn accept_fewer_places() {
    let mut post = build_asked().build_given(None);
    let plan = post.plan.as_mut().expect("The post has a plan.");
    plan.places.remove(0);
    plan.goes_out_at = read_moment("2026-12-30T18:00:00Z");
    assert_eq!(post.find_yes_step(), YesStep::Given);
}

#[test]
fn wait_after_the_wish() {
    assert!(build_asked().build_with_wish(" \n ", None).is_err());
    let post = build_asked().build_with_wish("Say the price", None);
    let mut post = post.expect("The wish has words.");
    assert_eq!(post.find_yes_step(), YesStep::Change);
    assert!(post.is_held());
    post.words.text = "It costs $18".into();
    assert_eq!(post.find_yes_step(), YesStep::Waits);
}

#[test]
fn read_post_by_role() {
    let given = build_asked().build_given(None);
    let mut owned = given.clone().build_for_owner();
    owned.words.text = "Words of the owner".into();
    assert_eq!(owned.find_yes_step(), YesStep::Free);
    let mut edited = owned.build_for_editor();
    assert_eq!(edited.find_yes_step(), YesStep::Given);
    edited.words.text = "Words of the editor".into();
    assert_eq!(edited.find_yes_step(), YesStep::Waits);
    let waiting = build_asked().build_for_owner();
    assert_eq!(waiting.find_yes_step(), YesStep::Waits);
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
