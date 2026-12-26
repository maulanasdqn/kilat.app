#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use kilat_api::http::marketing::plan_turns::send_reminders;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use kilat_core::domain::team::TeamRepository;
use serde_json::{json, Value};

const PATH: &str = "/account/phone";

fn build_phone(name: &str) -> Value {
    let address = format!("https://phones.test/{name}");
    json!({ "address": address, "public_key": "key", "secret": "secret" })
}

async fn save_phone(world: &PostWorld, name: &str) -> StatusCode {
    let answer = world.send((Method::PUT, PATH), build_phone(name)).await;
    answer.status
}

async fn create_due(world: &PostWorld, minutes: i64) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await;
    let plan = json!({ "places": ["instagram"], "time_zone": "America/New_York" });
    let planned = world.update_post(&post, ("plan", plan)).await.json;
    save_due(world, &planned, minutes).await;
    planned
}

async fn save_due(world: &PostWorld, planned: &Value, minutes: i64) {
    let mut post: Post = serde_json::from_value(planned.clone()).unwrap();
    post.plan.as_mut().unwrap().goes_out_at = Utc::now() + Duration::minutes(minutes);
    world.posts.save_post(&post).await.unwrap();
}

async fn build_world() -> PostWorld {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts
        .accept_email_link("first@example.com", &world.cookie)
        .await;
    world
}

async fn run_turn(world: &PostWorld, minutes: i64) -> (usize, usize) {
    let now = Utc::now() + Duration::minutes(minutes);
    send_reminders(&world.accounts.state, now).await.unwrap();
    let mails = world.accounts.mailer.list_mails();
    let mails = mails
        .iter()
        .filter(|mail| mail.subject.contains("time to post"));
    (world.accounts.people.list_messages().len(), mails.count())
}

#[tokio::test]
async fn send_phone_before_mail() {
    let world = build_world().await;
    assert_eq!(save_phone(&world, "one").await, StatusCode::OK);
    let planned = create_due(&world, 0).await;
    assert_eq!(run_turn(&world, 0).await, (1, 0));
    let messages = world.accounts.people.list_messages();
    let (address, message) = &messages[0];
    assert_eq!(address, "https://phones.test/one");
    assert_eq!(message.title, "Time to post on Instagram");
    assert_eq!(message.text, "Fresh beans");
    let path = format!("/publish/{}", planned["id"].as_str().unwrap());
    assert_eq!(message.path, path);
    assert_eq!(run_turn(&world, 9).await, (1, 0));
    assert_eq!(run_turn(&world, 11).await, (1, 1));
    assert_eq!(run_turn(&world, 12).await, (1, 1));
}

#[tokio::test]
async fn stop_mail_of_posted() {
    let world = build_world().await;
    save_phone(&world, "one").await;
    let planned = create_due(&world, 0).await;
    assert_eq!(run_turn(&world, 0).await, (1, 0));
    let place = json!({ "place": "instagram" });
    let path = format!("/posts/{}/posted", planned["id"].as_str().unwrap());
    let answer = world.send((Method::POST, path.as_str()), place).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(run_turn(&world, 11).await, (1, 0));
}

#[tokio::test]
async fn send_again_after_move() {
    let world = build_world().await;
    save_phone(&world, "one").await;
    let planned = create_due(&world, 0).await;
    assert_eq!(run_turn(&world, 0).await, (1, 0));
    save_due(&world, &planned, 30).await;
    assert_eq!(run_turn(&world, 15).await, (1, 0));
    assert_eq!(run_turn(&world, 31).await, (2, 0));
    assert_eq!(run_turn(&world, 41).await, (2, 1));
}

#[tokio::test]
async fn send_mail_without_phone() {
    for name in ["gone", "silent"] {
        let world = build_world().await;
        save_phone(&world, name).await;
        create_due(&world, 0).await;
        assert_eq!(run_turn(&world, 0).await, (0, 1));
        assert_eq!(run_turn(&world, 11).await, (0, 1));
        let own = world.send((Method::GET, PATH), Value::Null).await.json;
        assert_eq!(own["address"].is_null(), name == "gone", "{own}");
    }
}

#[tokio::test]
async fn stop_phone_after_logout() {
    let world = build_world().await;
    save_phone(&world, "one").await;
    let own = world.send((Method::GET, PATH), Value::Null).await.json;
    assert_eq!(own["address"], "https://phones.test/one");
    assert_eq!(own["public_key"], "public");
    let own = world.send((Method::DELETE, PATH), Value::Null).await.json;
    assert!(own["address"].is_null());
    save_phone(&world, "one").await;
    create_due(&world, 0).await;
    let answer = world
        .send((Method::DELETE, "/account/session"), Value::Null)
        .await;
    assert!(answer.status.is_success(), "{}", answer.status);
    assert_eq!(run_turn(&world, 0).await, (0, 1));
    let answer = world.send((Method::GET, PATH), Value::Null).await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reject_unknown_service() {
    let world = build_world().await;
    let phone = json!({ "address": "https://example.com/a", "public_key": "k", "secret": "s" });
    let answer = world.send((Method::PUT, PATH), phone).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

async fn save_brand(world: &PostWorld, name: &str) {
    let body = json!({
        "step": "done", "name": name, "offer": "Coffee", "product_types": ["Coffee beans"],
    });
    let answer = world.send((Method::PUT, "/brand"), body).await;
    assert!(answer.status.is_success(), "{}", answer.json);
}

#[tokio::test]
async fn show_brand_of_post() {
    let world = CreditWorld::build(500).await;
    save_brand(&world.posts, "Northbeam Coffee").await;
    let checkout = (Method::POST, "/credits/checkout");
    let bill = world.posts.send(checkout, json!({ "plan": "pro" })).await;
    assert_eq!(bill.status, StatusCode::OK, "{}", bill.json);
    save_phone(&world.posts, "one").await;
    create_due(&world.posts, 0).await;
    let add = (Method::POST, "/account/brands");
    let added = world.posts.send(add, Value::Null).await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.json);
    save_brand(&world.posts, "Tally Jar").await;
    assert_eq!(run_turn(&world.posts, 0).await.0, 1);
    let messages = world.posts.accounts.people.list_messages();
    let title = "Northbeam Coffee: time to post on Instagram";
    assert_eq!(messages[0].1.title, title);
}

#[tokio::test]
async fn send_reminder_to_owner() {
    let world = build_world().await;
    let accounts = &world.accounts;
    let editor = "tess@example.com";
    let cookie = accounts.create_person_session(editor).await;
    accounts.accept_email_link(editor, &cookie).await;
    accounts
        .people
        .join_workspace((editor, "first@example.com"));
    let signed_in = accounts
        .state
        .accounts
        .service
        .find_session(cookie.split_once('=').unwrap().1);
    let tess = signed_in.await.unwrap().unwrap();
    let mut post: Post = serde_json::from_value(create_due(&world, -20).await).unwrap();
    let plan = post.plan.as_mut().unwrap();
    plan.planned_by = Some(tess.person.id);
    plan.goes_out_at = Utc::now() - Duration::minutes(20);
    world.posts.save_post(&post).await.unwrap();
    let id = tess.tenant.id;
    assert!(accounts
        .people
        .remove_person(id, tess.person.id)
        .await
        .unwrap());
    assert_eq!(run_turn(&world, 0).await, (0, 1));
    let mails = accounts.mailer.list_mails();
    let mail = mails
        .iter()
        .find(|mail| mail.subject.contains("time to post"));
    assert_eq!(mail.unwrap().to, "first@example.com");
}
