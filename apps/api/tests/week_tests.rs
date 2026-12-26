#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const IDEAS: &str = "/plan/ideas";
const WRITING: &str = "/plan/writing";

async fn load_json(world: &PostWorld, path: &str) -> Value {
    let answer = world.send((Method::GET, path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn list_choices(world: &PostWorld) -> Vec<Value> {
    let page = load_json(world, IDEAS).await;
    let ideas = page["ideas"].as_array().unwrap().iter();
    let build = |idea: &Value| {
        let name = idea["product"]["title"].as_str().unwrap();
        let title = format!("Say why people buy {name}");
        json!({ "title": title, "theme": title, "product_id": idea["product_id"],
            "angle": idea["reason"]["angle"] })
    };
    ideas.map(build).collect()
}

fn list_keys(page: &Value) -> Vec<&Value> {
    let ideas = page["ideas"].as_array().unwrap().iter();
    ideas.map(|idea| &idea["key"]).collect()
}

async fn wait_for_batch(world: &PostWorld, is_watched: bool) -> Value {
    for _ in 0..400 {
        if is_watched {
            let seen = (Method::POST, "/plan/writing/seen");
            world.send(seen, Value::Null).await;
        }
        let batch = load_json(world, WRITING).await;
        if batch["is_running"] == false {
            return batch;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("The posts are not ready.");
}

async fn send_week(world: &PostWorld, ideas: &[Value]) -> StatusCode {
    let body = json!({ "ideas": ideas });
    let answer = world.send((Method::POST, WRITING), body).await;
    answer.status
}

fn list_subjects(world: &PostWorld) -> Vec<String> {
    let mails = world.accounts.mailer.list_mails().into_iter();
    let subjects = mails.map(|mail| mail.subject);
    let own = subjects.filter(|text| text.contains("posts"));
    own.collect()
}

#[tokio::test]
async fn write_two_posts() {
    let world = PostWorld::build().await;
    assert_eq!(load_json(&world, WRITING).await, Value::Null);
    let page = load_json(&world, IDEAS).await;
    assert_eq!(page["posts_left"], 3);
    assert_eq!(page["ideas"][0]["product"]["title"], "Coffee grinder");
    let reason = json!({ "kind": "quiet_product", "place": 1, "angle": "reason",
        "last_days": null, "is_again": false });
    assert_eq!(page["ideas"][0]["reason"], reason);
    let ideas = list_choices(&world).await;
    assert_eq!(ideas.len(), 2);
    assert_eq!(send_week(&world, &ideas).await, StatusCode::ACCEPTED);
    let batch = wait_for_batch(&world, false).await;
    assert_eq!(batch["ready"], 2, "{batch}");
    let rows = batch["rows"].as_array().unwrap();
    assert_eq!(rows[0]["title"], "Fresh beans, take Coffee grinder");
    assert_ne!(rows[0]["time"]["date"], rows[1]["time"]["date"]);
    let requests = world.writer.requests.lock().unwrap().clone();
    assert_eq!(requests[0].facts.product, "Coffee grinder");
    assert_eq!(requests[1].facts.product, "House Blend 250 g");
    assert_eq!(requests[0].facts.words_of_the_owner, None);
    let theme = requests[0].theme.as_deref();
    assert_eq!(theme, Some("Say why people buy Coffee grinder"));
    let next = load_json(&world, IDEAS).await;
    assert_eq!(next["posts_left"], 1);
    let old = list_keys(&page);
    let new = list_keys(&next);
    assert_eq!(new.len(), 2);
    assert!(new.iter().all(|key| !old.contains(key)), "{new:?}");
}

#[tokio::test]
async fn send_mail_after_leave() {
    let world = PostWorld::build().await;
    let ideas = list_choices(&world).await;
    send_week(&world, &ideas).await;
    wait_for_batch(&world, true).await;
    tokio::time::sleep(Duration::from_millis(30)).await;
    world
        .send((Method::POST, "/plan/writing/seen"), Value::Null)
        .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(list_subjects(&world), Vec::<String>::new());
    let other = PostWorld::build().await;
    let accounts = &other.accounts;
    accounts
        .accept_email_link("first@example.com", &other.cookie)
        .await;
    send_week(&other, &list_choices(&other).await).await;
    wait_for_batch(&other, false).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let subjects = list_subjects(&other);
    assert_eq!(subjects.len(), 1, "{subjects:?}");
    assert!(subjects[0].ends_with("your 2 posts are ready"));
}

#[tokio::test]
async fn retry_failed_post() {
    let world = PostWorld::build().await;
    world.writer.is_broken.store(true, Ordering::Relaxed);
    let ideas = list_choices(&world).await;
    send_week(&world, &ideas).await;
    let batch = wait_for_batch(&world, true).await;
    assert_eq!(batch["ready"], 0);
    assert_eq!(batch["rows"][0]["state"], "failed");
    assert_eq!(batch["rows"][0]["time"], Value::Null);
    assert_eq!(load_json(&world, IDEAS).await["posts_left"], 3);
    world.writer.is_broken.store(false, Ordering::Relaxed);
    let retry = (Method::POST, "/plan/writing/1");
    let answer = world.send(retry, Value::Null).await;
    assert_eq!(answer.status, StatusCode::ACCEPTED);
    let batch = wait_for_batch(&world, true).await;
    let states: Vec<&Value> = batch["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| &row["state"])
        .collect();
    assert_eq!(states, ["failed", "ready"]);
    let missing = (Method::POST, "/plan/writing/7");
    let answer = world.send(missing, Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn reject_same_first_line() {
    let world = PostWorld::build().await;
    let ideas = list_choices(&world).await;
    let same = [ideas[0].clone(), ideas[0].clone()];
    send_week(&world, &same).await;
    let batch = wait_for_batch(&world, true).await;
    let rows = batch["rows"].as_array().unwrap();
    assert_eq!(rows[0]["state"], "ready");
    assert_eq!(rows[1]["state"], "failed");
    let requests = world.writer.requests.lock().unwrap().clone();
    assert_eq!(
        requests.last().unwrap().taken_lines,
        ["Fresh beans, take Coffee grinder"]
    );
    assert_eq!(load_json(&world, IDEAS).await["posts_left"], 2);
}

#[tokio::test]
async fn hide_one_idea() {
    let world = PostWorld::build().await;
    let page = load_json(&world, IDEAS).await;
    let key = page["ideas"][0]["key"].as_str().unwrap().to_string();
    let path = format!("{IDEAS}/{key}");
    let answer = world.send((Method::DELETE, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    let page = load_json(&world, IDEAS).await;
    assert_eq!(page["ideas"][1]["key"], format!("{key}:use"));
    assert_ne!(page["ideas"][0]["key"], key);
    world.send((Method::PUT, &path), Value::Null).await;
    let page = load_json(&world, IDEAS).await;
    assert_eq!(page["ideas"][0]["key"], key);
    let wrong = (Method::DELETE, "/plan/ideas/joke");
    let answer = world.send(wrong, Value::Null).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn reject_wrong_count() {
    let world = PostWorld::build().await;
    let idea = list_choices(&world).await[0].clone();
    assert_eq!(send_week(&world, &[]).await, StatusCode::BAD_REQUEST);
    let many = vec![idea.clone(); 6];
    assert_eq!(send_week(&world, &many).await, StatusCode::BAD_REQUEST);
    let few = vec![idea; 4];
    assert_eq!(send_week(&world, &few).await, StatusCode::PAYMENT_REQUIRED);
}
