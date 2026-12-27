#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::account_world::{AccountWorld, Answer};
use common::credit_world::{CreditWorld, PLAN};
use kilat_api::http::marketing::post_letters::send_daily_mails;
use serde_json::{json, Value};
use uuid::Uuid;

const BRANDS: &str = "/account/brands";
const EMAIL: &str = "sam@example.com";

async fn add_brand(world: &CreditWorld) -> Answer {
    world.posts.send((Method::POST, BRANDS), Value::Null).await
}

async fn save_name(world: &CreditWorld, name: &str) {
    let body = json!({
        "step": "done", "name": name, "offer": "Coffee", "product_types": ["Coffee beans"],
    });
    let answer = world.posts.send((Method::PUT, "/brand"), body).await;
    assert!(answer.status.is_success(), "{}", answer.json);
}

async fn start_plan(world: &CreditWorld, plan: &str) {
    let call = (Method::POST, "/credits/checkout");
    let answer = world.posts.send(call, json!({ "plan": plan })).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
}

#[tokio::test]
async fn show_bigger_plan() {
    let world = CreditWorld::build(500).await;
    world.load(PLAN).await;
    let page = world.load(BRANDS).await;
    assert_eq!(page["can_add"], false);
    assert_eq!(page["offer"]["plan"], "pro");
    assert_eq!(page["offer"]["brands"], 3);
    assert_eq!(page["offer"]["cents"], 9_900);
    assert_eq!(page["credits_left"], 500);
    let shared = json!([{ "brand_ids": [page["brands"][0]["id"]], "credits_left": 500, "ended_plan": null }]);
    assert_eq!(page["shared_credits"], shared);
    assert_eq!(page["brands"].as_array().unwrap().len(), 1);
    let refused = add_brand(&world).await;
    assert_eq!(refused.status, StatusCode::PAYMENT_REQUIRED);
}

#[tokio::test]
async fn open_two_brands() {
    let world = CreditWorld::build(500).await;
    save_name(&world, "Northbeam Coffee").await;
    start_plan(&world, "pro").await;
    let page = world.load(BRANDS).await;
    assert_eq!(
        (&page["can_add"], &page["offer"]),
        (&json!(true), &Value::Null)
    );
    let first = page["brands"][0]["id"].clone();
    let added = add_brand(&world).await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.json);
    assert_eq!(added.json["brand_count"], 2);
    assert_eq!(added.json["brand_name"], Value::Null);
    let second = added.json["extra_brand_id"].clone();
    assert_ne!(first, second);
    assert_eq!(world.load("/brand").await["name"], "");
    save_name(&world, "Tally Jar").await;
    let page = world.load(BRANDS).await;
    let names = [&page["brands"][0]["name"], &page["brands"][1]["name"]];
    assert_eq!(names, ["Northbeam Coffee", "Tally Jar"]);
    assert_eq!(page["brands"][1]["is_open"], true);
    let post_id = Uuid::new_v4();
    let owner: Uuid = first.as_str().unwrap().parse().unwrap();
    world.posts.accounts.people.save_post_owner(post_id, owner);
    let path = format!("{BRANDS}/posts/{post_id}");
    let opened = world.posts.send((Method::POST, &path), Value::Null).await;
    assert_eq!(opened.json["brand_name"], "Northbeam Coffee");
    let path = format!("{BRANDS}/{}/open", second.as_str().unwrap());
    let opened = world.posts.send((Method::POST, &path), Value::Null).await;
    assert_eq!(opened.json["brand_name"], "Tally Jar");
    let path = format!("{BRANDS}/{}/open", first.as_str().unwrap());
    let opened = world.posts.send((Method::POST, &path), Value::Null).await;
    assert_eq!(opened.json["brand_name"], "Northbeam Coffee");
    assert_eq!(opened.json["extra_brand_id"], Value::Null);
    assert_eq!(world.load("/brand").await["name"], "Northbeam Coffee");
}

#[tokio::test]
async fn hide_brands_of_others() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let other = world.create_person_session("ana@example.com").await;
    let send = |method, path: String, cookie: String| {
        let world = &world;
        async move {
            world
                .send((method, &path), Some(&cookie), Value::Null)
                .await
        }
    };
    let page = send(Method::GET, BRANDS.into(), other.clone()).await.json;
    assert_eq!(
        (&page["can_add"], &page["offer"]),
        (&json!(false), &Value::Null)
    );
    let id: Uuid = page["brands"][0]["id"].as_str().unwrap().parse().unwrap();
    let refused = send(Method::POST, format!("{BRANDS}/{id}/open"), cookie.clone()).await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND);
    let post_id = Uuid::new_v4();
    world.people.save_post_owner(post_id, id);
    let path = format!("{BRANDS}/posts/{post_id}");
    for reader in [cookie, other] {
        let refused = send(Method::POST, path.clone(), reader).await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);
    }
    let visitor = world.send((Method::GET, BRANDS), None, Value::Null).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn count_competitors_of_account() {
    let world = CreditWorld::build(500).await;
    start_plan(&world, "pro").await;
    let save = |name: String| {
        let world = &world;
        async move {
            let body = json!({ "brand": name });
            let call = (Method::POST, "/brands/followed");
            world.posts.send(call, body).await
        }
    };
    for index in 0..5 {
        let saved = save(format!("Brand {index}")).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT, "{}", saved.json);
    }
    assert_eq!(add_brand(&world).await.status, StatusCode::CREATED);
    assert_eq!(world.load("/brands/followed").await, json!([]));
    let refused = save("Brand 5".into()).await;
    assert_eq!(refused.status, StatusCode::PAYMENT_REQUIRED);
    let text = refused.json["error"].as_str().unwrap_or_default();
    assert!(text.ends_with("for all your brands."), "{}", refused.json);
}

async fn create_draft(world: &CreditWorld, idea: &str) -> Value {
    let key = format!("images/{}", "a".repeat(64));
    let body = json!({ "idea": idea, "product_text": idea, "image_key": key });
    let added = world.posts.send((Method::POST, "/posts"), body).await;
    assert!(added.status.is_success(), "{}", added.json);
    let id = added.json["id"].as_str().unwrap();
    world.posts.wait_for_post(id).await
}

#[tokio::test]
async fn send_work_of_brands() {
    let world = CreditWorld::build(500).await;
    let accounts = &world.posts.accounts;
    accounts
        .accept_email_link("first@example.com", &world.posts.cookie)
        .await;
    save_name(&world, "Northbeam Coffee").await;
    world.load("/posts/waiting?time_zone=UTC").await;
    create_draft(&world, "Fresh beans").await;
    start_plan(&world, "pro").await;
    assert_eq!(add_brand(&world).await.status, StatusCode::CREATED);
    save_name(&world, "Tally Jar").await;
    create_draft(&world, "Your week").await;
    let day = (Utc::now() + Duration::days(1)).date_naive();
    let morning = day.and_hms_opt(8, 30, 0).unwrap().and_utc();
    let count = accounts.mailer.list_mails().len();
    send_daily_mails(&accounts.state, morning).await.unwrap();
    let mails = accounts.mailer.list_mails().split_off(count);
    assert_eq!(mails.len(), 1);
    assert_eq!(
        mails[0].subject,
        "Northbeam Coffee and Tally Jar: 2 posts need you"
    );
    assert!(mails[0].text.contains("\nTally Jar. Finished"));
}

async fn create_plan(world: &CreditWorld, idea: &str) {
    let post = create_draft(world, idea).await;
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let words = json!({ "first_line": idea, "text": "Ours do.", "last_line": "" });
    world.posts.send((Method::PUT, &path), words).await;
    let plan =
        json!({ "places": ["instagram"], "time_zone": "UTC", "time": { "kind": "tomorrow" } });
    let planned = world.posts.update_post(&post, ("plan", plan)).await;
    assert_eq!(planned.status, StatusCode::OK, "{}", planned.json);
}

#[tokio::test]
async fn count_work_of_brands() {
    let world = CreditWorld::build(500).await;
    let accounts = &world.posts.accounts;
    let email = "first@example.com";
    accounts.accept_email_link(email, &world.posts.cookie).await;
    save_name(&world, "Northbeam Coffee").await;
    start_plan(&world, "pro").await;
    create_plan(&world, "Fresh beans").await;
    let work = world.load("/credits/work").await;
    assert_eq!((&work["posts"], &work["brands"]), (&json!(1), &json!(1)));
    add_brand(&world).await;
    save_name(&world, "Tally Jar").await;
    create_plan(&world, "Your week").await;
    let work = world.load("/credits/work").await;
    assert_eq!((&work["posts"], &work["brands"]), (&json!(2), &json!(2)));
    let plans = ["planned", "planned_brands"].map(|name| work[name].as_array().unwrap().len());
    assert_eq!(plans, [2, 2]);
}
