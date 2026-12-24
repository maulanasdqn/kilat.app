#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::{AccountWorld, PASSWORD, TEAM_EMAIL};
use serde_json::{json, Value};

const FIRST: &str = "sam@example.com";
const SECOND: &str = "kim@example.com";

#[tokio::test]
async fn reject_visitors_everywhere() {
    let world = AccountWorld::build().await;
    let reads = [
        "/account",
        "/ads",
        "/shops",
        "/products",
        "/advertisers",
        "/search?q=a",
        "/folders",
        "/jobs",
        "/techniques",
        "/videos",
        "/usage",
        "/shops/export",
    ];
    for path in reads {
        let answer = world.send((Method::GET, path), None, Value::Null).await;
        assert_eq!(answer.status, StatusCode::UNAUTHORIZED, "{path} is open.");
    }
    for path in ["/folders", "/collect", "/ads", "/shops/tracked", "/videos"] {
        let body = json!({ "name": "a", "domain": "a.com", "source": "shopify", "query": "a.com" });
        let answer = world.send((Method::POST, path), None, body).await;
        assert!(answer.status.is_client_error(), "{path} is open.");
    }
}

#[tokio::test]
async fn hide_other_account_rows() {
    let world = AccountWorld::build().await;
    let first = world.create_person_session(FIRST).await;
    let second = world.create_person_session(SECOND).await;
    let folder = world
        .send(
            (Method::POST, "/folders"),
            Some(&first),
            json!({ "name": "Hooks" }),
        )
        .await;
    assert_eq!(folder.status, StatusCode::CREATED);
    let mine = world
        .send((Method::GET, "/folders"), Some(&first), Value::Null)
        .await;
    assert_eq!(mine.json.as_array().map(Vec::len), Some(1));
    let other = world
        .send((Method::GET, "/folders"), Some(&second), Value::Null)
        .await;
    assert_eq!(other.json.as_array().map(Vec::len), Some(0));
    let path = format!("/folders/{}", folder.json["id"].as_str().unwrap());
    let stolen = world
        .send((Method::DELETE, &path), Some(&second), Value::Null)
        .await;
    assert_eq!(stolen.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn save_tracking_per_workspace() {
    let world = AccountWorld::build().await;
    let first = world.create_person_session(FIRST).await;
    let second = world.create_person_session(SECOND).await;
    let path = format!("/shops/{}/tracked", world.shop.id);
    let early = world
        .send((Method::PUT, &path), Some(&first), Value::Null)
        .await;
    assert_eq!(early.status, StatusCode::OK);
    assert_eq!(early.json["is_tracked"], json!(true));
    let undone = world
        .send((Method::DELETE, &path), Some(&first), Value::Null)
        .await;
    assert_eq!(undone.status, StatusCode::OK);
    let body = json!({ "domain": "https://glow.com/" });
    let tracked = world
        .send((Method::POST, "/shops/tracked"), Some(&first), body)
        .await;
    assert_eq!(tracked.status, StatusCode::OK);
    assert_eq!(tracked.json["is_tracked"], json!(true));
    for (cookie, count) in [(&first, 1), (&second, 0)] {
        let path = "/shops?tracked=true";
        let answer = world
            .send((Method::GET, path), Some(cookie), Value::Null)
            .await;
        assert_eq!(answer.json["data"].as_array().map(Vec::len), Some(count));
    }
    let all = world
        .send((Method::GET, "/shops"), Some(&second), Value::Null)
        .await;
    assert_eq!(all.json["data"][0]["is_tracked"], json!(false));
}

#[tokio::test]
async fn open_pages_for_team() {
    let world = AccountWorld::build().await;
    let customer = world.create_person_session(FIRST).await;
    world.accept_email_link(FIRST, &customer).await;
    let team = world.create_person_session(TEAM_EMAIL).await;
    let pages = [
        "/jobs",
        "/admin/tenants",
        "/admin/metrics",
        "/shops/tracked/domains",
    ];
    for path in pages {
        for cookie in [&customer, &team] {
            let answer = world
                .send((Method::GET, path), Some(cookie), Value::Null)
                .await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN, "{path} is open.");
        }
    }
    let body = json!({ "source": "shopify", "query": "glow.com" });
    let collect = world
        .send((Method::POST, "/collect"), Some(&customer), body)
        .await;
    assert_eq!(collect.status, StatusCode::FORBIDDEN);
    world.accept_email_link(TEAM_EMAIL, &team).await;
    for path in pages {
        let answer = world
            .send((Method::GET, path), Some(&team), Value::Null)
            .await;
        assert_eq!(answer.status, StatusCode::OK, "{path} is closed.");
    }
}

#[tokio::test]
async fn reject_logins_alike() {
    let world = AccountWorld::build().await;
    world.create_person_session(FIRST).await;
    let call = || (Method::POST, "/account/session");
    let wrong = json!({ "email": FIRST, "password": "wrong password" });
    let unknown = json!({ "email": SECOND, "password": PASSWORD });
    let wrong = world.send(call(), None, wrong).await;
    let unknown = world.send(call(), None, unknown).await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!((wrong.status, wrong.json), (unknown.status, unknown.json));
    let right = json!({ "email": FIRST, "password": PASSWORD });
    let answer = world.send(call(), None, right).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.json["email"], json!(FIRST));
    let cookie = answer.cookie.unwrap();
    let ended = world
        .send(
            (Method::DELETE, "/account/session"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(ended.status, StatusCode::NO_CONTENT);
    let after = world
        .send((Method::GET, "/account"), Some(&cookie), Value::Null)
        .await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn stop_password_guesses() {
    let world = AccountWorld::build().await;
    let mut last = StatusCode::OK;
    for _ in 0..11 {
        let body = json!({ "email": FIRST, "password": "wrong password" });
        last = world
            .send((Method::POST, "/account/session"), None, body)
            .await
            .status;
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn reset_hides_unknown_person() {
    let world = AccountWorld::build().await;
    world.create_person_session(FIRST).await;
    for email in [FIRST, SECOND] {
        let body = json!({ "email": email });
        let answer = world
            .send((Method::POST, "/account/reset"), None, body)
            .await;
        assert_eq!(answer.status, StatusCode::ACCEPTED);
        assert_eq!(answer.json, Value::Null);
    }
}
