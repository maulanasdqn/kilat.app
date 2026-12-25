#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use chrono::{Duration, Utc};
use common::build_marketing_state;
use common::post_world::PostWorld;
use kilat_api::http::marketing::blog_state::BlogState;
use kilat_api::http::marketing::post_delivery::send_blog_posts;
use kilat_core::adapter::memory::{
    FakeBlog, MemoryBlogRepository, MemoryMediaStore, MemoryPostRepository,
};
use kilat_core::application::blog_service::{BlogParts, BlogService};
use kilat_core::domain::blog::BlogProblem;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use kilat_core::infrastructure::secret_box::SecretBox;
use serde_json::{json, Value};

struct BlogWorld {
    world: PostWorld,
    site: Arc<FakeBlog>,
}

impl BlogWorld {
    async fn build() -> Self {
        let site = Arc::new(FakeBlog::default());
        let posts = Arc::new(MemoryPostRepository::default());
        let mut marketing = build_marketing_state();
        let service = BlogService::new(BlogParts {
            links: Arc::new(MemoryBlogRepository::default()),
            posts: posts.clone(),
            media: Arc::new(MemoryMediaStore::default()),
            site: site.clone(),
            vault: SecretBox::new(&STANDARD.encode([7; 32])).unwrap(),
        });
        marketing.blog = BlogState::new(Some(Arc::new(service)));
        let world = PostWorld::build_with(marketing, posts).await;
        Self { world, site }
    }

    async fn log_in(&self) -> Value {
        let body = json!({ "address": "https://NorthBeam.example/", "post_id": null });
        let page = self.world.send((Method::POST, "/blog/start"), body).await;
        assert_eq!(page.status, StatusCode::OK, "{}", page.json);
        let link = url::Url::parse(page.json["approve_page"].as_str().unwrap()).unwrap();
        let back = link.query_pairs().find(|(name, _)| name == "success_url");
        let back = url::Url::parse(&back.unwrap().1).unwrap();
        assert_eq!(back.path(), "/blog/connected");
        let key = back.query_pairs().next().unwrap().1.to_string();
        json!({ "key": key, "user": "sam", "password": "abcd efgh" })
    }

    async fn finish(&self) {
        let body = self.log_in().await;
        let call = (Method::POST, "/blog/finish");
        let answer = self.world.send(call, body).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
        assert_eq!(answer.json["name"], "northbeam.example");
    }

    async fn plan_post(&self) -> Value {
        let world = &self.world;
        let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
        let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": "" });
        let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
        let post = world.send((Method::PUT, path.as_str()), words).await.json;
        let plan = json!({ "places": ["wordpress"], "time_zone": "America/New_York" });
        let planned = world.update_post(&post, ("plan", plan)).await;
        assert_eq!(planned.status, StatusCode::OK, "{}", planned.json);
        planned.json
    }

    async fn send_now(&self, planned: &Value) -> Value {
        let mut post: Post = serde_json::from_value(planned.clone()).unwrap();
        let plan = post.plan.as_mut().unwrap();
        plan.goes_out_at = Utc::now() - Duration::minutes(1);
        self.world.posts.save_post(&post).await.unwrap();
        let state = &self.world.accounts.state;
        send_blog_posts(state, Utc::now()).await.unwrap();
        self.read(&format!("/posts/{}", post.id)).await
    }

    async fn read(&self, path: &str) -> Value {
        self.world.send((Method::GET, path), Value::Null).await.json
    }
}

#[tokio::test]
async fn hide_closed_blog() {
    let world = PostWorld::build().await;
    let blog = world.send((Method::GET, "/blog"), Value::Null).await;
    assert_eq!(blog.json["is_open"], json!(false));
    let body = json!({ "address": "northbeam.example" });
    let start = world.send((Method::POST, "/blog/start"), body).await;
    assert_eq!(start.status, StatusCode::SERVICE_UNAVAILABLE);
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let plan = json!({ "places": ["wordpress"], "time_zone": "UTC" });
    let planned = world.update_post(&post, ("plan", plan)).await;
    assert_eq!(planned.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn send_planned_post() {
    let blog = BlogWorld::build().await;
    let planned = blog.plan_post().await;
    assert_eq!(planned["plan"]["auto_places"], json!([]));
    blog.finish().await;
    let path = format!("/posts/{}", planned["id"].as_str().unwrap());
    let planned = blog.read(&path).await;
    assert_eq!(planned["plan"]["auto_places"], json!(["wordpress"]));
    assert_eq!(blog.read("/blog").await["planned_count"], 1);
    let sent = blog.send_now(&planned).await;
    assert_eq!(sent["plan"], Value::Null);
    assert_eq!(sent["posted"][0]["link"], "https://northbeam.example/?p=1");
    let week = blog.read("/plan").await;
    let row = &week["days"][0]["posted"][0];
    assert_eq!(
        (&row["is_auto"], &row["place"]),
        (&json!(true), &json!("wordpress"))
    );
    assert_eq!(blog.site.list_published()[0].title, "Fresh beans.");
}

#[tokio::test]
async fn use_login_once() {
    let blog = BlogWorld::build().await;
    let body = blog.log_in().await;
    let call = || (Method::POST, "/blog/finish");
    let accounts = &blog.world.accounts;
    let other = accounts.create_person_session("other@example.com").await;
    let stolen = accounts.send(call(), Some(&other), body.clone()).await;
    assert_eq!(stolen.status, StatusCode::BAD_REQUEST);
    let late = blog.world.send(call(), body).await;
    assert_eq!(late.status, StatusCode::BAD_REQUEST);
    let missing = json!({ "address": "missing.example" });
    let missing = blog
        .world
        .send((Method::POST, "/blog/start"), missing)
        .await;
    let text = missing.json["error"].to_string();
    assert!(text.contains("such as blog.missing.example?"), "{text}");
    let wrong = json!({ "address": "a.example", "user": "sam", "password": "wrong" });
    let wrong = blog
        .world
        .send((Method::POST, "/blog/password"), wrong)
        .await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn show_stopped_post() {
    let blog = BlogWorld::build().await;
    let (world, person) = (&blog.world, "first@example.com");
    world
        .accounts
        .accept_email_link(person, &world.cookie)
        .await;
    blog.finish().await;
    let planned = blog.plan_post().await;
    blog.site.set_problem(Some(BlogProblem::Login));
    let stopped = blog.send_now(&planned).await;
    assert_eq!(stopped["send_problem"], "login");
    assert_eq!(stopped["is_due"], json!(true));
    let mails = world.accounts.mailer.list_mails();
    let subject = "Glow: “Fresh beans” did not go out to WordPress";
    assert_eq!(mails.last().unwrap().subject, subject);
    let waiting = blog.read("/posts/waiting").await;
    assert_eq!(waiting[0]["task"], "stopped");
    let again = world.update_post(&planned, ("delivery", Value::Null)).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    blog.site.set_problem(None);
    blog.finish().await;
    let state = &world.accounts.state;
    send_blog_posts(state, Utc::now()).await.unwrap();
    assert_eq!(blog.site.list_published().len(), 1);
}

#[tokio::test]
async fn post_by_hand_after_problem() {
    let blog = BlogWorld::build().await;
    blog.finish().await;
    let planned = blog.plan_post().await;
    blog.site.set_problem(Some(BlogProblem::Refused));
    let stopped = blog.send_now(&planned).await;
    assert_eq!(stopped["send_problem"], "refused");
    let again = blog.world.update_post(&planned, ("delivery", Value::Null));
    let again = again.await;
    assert_eq!(again.json["is_sending"], json!(true));
    let path = format!("/posts/{}/delivery", planned["id"].as_str().unwrap());
    let call = (Method::DELETE, path.as_str());
    let by_hand = blog.world.send(call, Value::Null).await.json;
    assert_eq!(by_hand["plan"]["auto_places"], json!([]));
    let body = json!({ "place": "wordpress" });
    let posted = blog.world.update_post(&planned, ("posted", body)).await;
    assert_eq!(posted.json["posted"][0]["is_auto"], json!(false));
}

#[tokio::test]
async fn delete_blog_login() {
    let blog = BlogWorld::build().await;
    blog.finish().await;
    let planned = blog.plan_post().await;
    let deleted = blog.world.send((Method::DELETE, "/blog"), Value::Null);
    assert_eq!(deleted.await.status, StatusCode::NO_CONTENT);
    assert_eq!(blog.read("/blog").await["name"], Value::Null);
    let path = format!("/posts/{}", planned["id"].as_str().unwrap());
    assert_eq!(blog.read(&path).await["plan"]["auto_places"], json!([]));
}
