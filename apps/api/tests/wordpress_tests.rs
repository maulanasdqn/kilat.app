#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::header::{AUTHORIZATION, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Redirect;
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::adapter::wordpress::{OpenWeb, WordpressSite};
use kilat_core::domain::blog::{BlogAccess, BlogHome, BlogLogin, BlogProblem, BlogSite};
use kilat_core::domain::blog_article::Article;
use kilat_core::domain::media::MediaObject;
use serde_json::{json, Value};

const GOOD_LOGIN: &str = "Basic c2FtOmFiY2QgZWZnaA==";

#[derive(Default)]
struct Blog {
    saved: Mutex<Vec<Value>>,
    pictures: Mutex<Vec<(String, String)>>,
}

type Answer = (StatusCode, Json<Value>);

fn has_login(headers: &HeaderMap) -> bool {
    headers
        .get(AUTHORIZATION)
        .is_some_and(|value| value == GOOD_LOGIN)
}

fn build_closed() -> Answer {
    let body = json!({ "code": "rest_not_logged_in" });
    (StatusCode::UNAUTHORIZED, Json(body))
}

async fn read_index(headers: HeaderMap) -> Json<Value> {
    let host = headers["host"].to_str().unwrap();
    let page = format!("http://{host}/wp-admin/authorize-application.php");
    Json(json!({
        "namespaces": ["oembed/1.0", "wp/v2"],
        "authentication": { "application-passwords": { "endpoints": { "authorization": page } } },
    }))
}

async fn read_person(headers: HeaderMap) -> Answer {
    if !has_login(&headers) {
        return build_closed();
    }
    let rights = json!({ "publish_posts": true, "upload_files": true });
    (StatusCode::OK, Json(json!({ "capabilities": rights })))
}

async fn save_picture(State(blog): State<Arc<Blog>>, headers: HeaderMap, body: Bytes) -> Answer {
    if body.len() > 8 {
        return (StatusCode::PAYLOAD_TOO_LARGE, Json(Value::Null));
    }
    let read = |name| headers[name].to_str().unwrap().to_string();
    let row = (read(CONTENT_TYPE), read(CONTENT_DISPOSITION));
    blog.pictures.lock().unwrap().push(row);
    (StatusCode::CREATED, Json(json!({ "id": 31 })))
}

async fn save_post(
    State(blog): State<Arc<Blog>>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Answer {
    if !has_login(&headers) {
        return build_closed();
    }
    blog.saved.lock().unwrap().push(body);
    let row = json!({ "id": 7, "status": "draft", "link": "http://blog/?p=7" });
    (StatusCode::CREATED, Json(row))
}

async fn update_post(
    State(blog): State<Arc<Blog>>,
    Path(id): Path<i64>,
    Json(body): Json<Value>,
) -> Answer {
    if id != 7 {
        return (StatusCode::NOT_FOUND, Json(Value::Null));
    }
    blog.saved.lock().unwrap().push(body);
    let row = json!({ "id": 7, "status": "publish", "link": "http://blog/sleep-well" });
    (StatusCode::OK, Json(row))
}

async fn start_blog() -> (String, Arc<Blog>) {
    let blog = Arc::new(Blog::default());
    let routes = Router::new()
        .route("/wp-json/", get(read_index))
        .route("/wp-json/wp/v2/users/me", get(read_person))
        .route("/wp-json/wp/v2/media", post(save_picture))
        .route("/wp-json/wp/v2/posts", post(save_post))
        .route("/wp-json/wp/v2/posts/{id}", post(update_post))
        .route(
            "/old/wp-json/",
            get(|| async { Redirect::permanent("/wp-json/") }),
        )
        .route(
            "/loop/wp-json/",
            get(|| async { Redirect::permanent("/loop/wp-json/") }),
        )
        .with_state(blog.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move { axum::serve(listener, routes).await });
    (address, blog)
}

fn build_site(has_local: bool) -> WordpressSite {
    WordpressSite::new(OpenWeb { has_local })
}

fn build_login(password: &str) -> BlogLogin {
    BlogLogin {
        user: "sam".to_string(),
        password: password.to_string(),
    }
}

fn build_article(size: usize) -> Article {
    Article {
        title: "Sleep well".to_string(),
        html: "<p>Ours do.</p>".to_string(),
        picture: Some(MediaObject {
            bytes: vec![1; size],
            content_type: "image/png".to_string(),
        }),
    }
}

async fn find_home(address: &str) -> BlogHome {
    build_site(true).find_home(address).await.unwrap()
}

#[tokio::test]
async fn find_wordpress_site() {
    let (address, _) = start_blog().await;
    let home = find_home(&address).await;
    assert_eq!(home.address, format!("http://{address}"));
    assert_eq!(home.api, format!("http://{address}/wp-json"));
    let page = format!("http://{address}/wp-admin/authorize-application.php");
    assert_eq!(home.approve_page, Some(page));
    assert_eq!(find_home(&format!("{address}/old")).await, home);
    for path in ["/loop", "/missing"] {
        let found = build_site(true)
            .find_home(&format!("{address}{path}"))
            .await;
        assert_eq!(found, Err(BlogProblem::Refused));
    }
    let closed = build_site(false).find_home(&address).await;
    assert!(closed.is_err());
}

#[tokio::test]
async fn validate_app_password() {
    let (address, _) = start_blog().await;
    let home = find_home(&address).await;
    for (password, wanted) in [("abcd efgh", Ok(())), ("other", Err(BlogProblem::Login))] {
        let login = build_login(password);
        let access = BlogAccess {
            home: &home,
            login: &login,
        };
        assert_eq!(build_site(true).validate_login(access).await, wanted);
    }
}

#[tokio::test]
async fn publish_one_draft() {
    let (address, blog) = start_blog().await;
    let (home, login) = (find_home(&address).await, build_login("abcd efgh"));
    let access = BlogAccess {
        home: &home,
        login: &login,
    };
    let (site, article) = (build_site(true), build_article(4));
    assert_eq!(site.save_draft(access, &article).await, Ok(7));
    let link = site.publish_draft(access, (7, &article)).await;
    assert_eq!(link.as_deref(), Ok("http://blog/sleep-well"));
    let picture = blog.pictures.lock().unwrap()[0].clone();
    let file = "attachment; filename=\"kilat.png\"".to_string();
    assert_eq!(picture, ("image/png".to_string(), file));
    let saved = blog.saved.lock().unwrap().clone();
    assert_eq!(saved[0]["status"], "draft");
    assert_eq!(saved[0]["featured_media"], 31);
    assert_eq!(saved[1]["status"], "publish");
    assert_eq!(saved[1]["content"], "<p>Ours do.</p>");
}

#[tokio::test]
async fn show_each_problem() {
    let (address, _) = start_blog().await;
    let (home, login) = (find_home(&address).await, build_login("other"));
    let access = BlogAccess {
        home: &home,
        login: &login,
    };
    let site = build_site(true);
    let big = site.save_draft(access, &build_article(9)).await;
    assert_eq!(big, Err(BlogProblem::Picture));
    let closed = site.save_draft(access, &build_article(4)).await;
    assert_eq!(closed, Err(BlogProblem::Login));
    let gone = site.publish_draft(access, (8, &build_article(4))).await;
    assert_eq!(gone, Err(BlogProblem::Gone));
    let silent = BlogHome {
        api: "http://127.0.0.1:1/wp-json".to_string(),
        ..home.clone()
    };
    let access = BlogAccess {
        home: &silent,
        login: &login,
    };
    let answer = site.validate_login(access).await;
    assert_eq!(answer, Err(BlogProblem::Silent));
}
