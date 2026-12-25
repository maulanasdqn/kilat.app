use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::adapter::wordpress::{OpenWeb, WordpressSite};
use kilat_core::domain::blog::{BlogAccess, BlogHome, BlogLogin, BlogProblem, BlogSite};
use kilat_core::domain::blog_article::Article;
use serde_json::json;

async fn start_blog(person: StatusCode) -> BlogHome {
    let rights = json!({ "capabilities": { "publish_posts": true, "upload_files": true } });
    let routes = Router::new()
        .route(
            "/wp-json/wp/v2/users/me",
            get(move || async move { (person, Json(rights)) }),
        )
        .route(
            "/wp-json/wp/v2/posts",
            post(|| async { StatusCode::FORBIDDEN }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await;
    let listener = listener.expect("The test server has a port.");
    let address = listener.local_addr().expect("The port has an address.");
    tokio::spawn(async move { axum::serve(listener, routes).await });
    BlogHome {
        address: format!("http://{address}"),
        api: format!("http://{address}/wp-json"),
        approve_page: None,
    }
}

#[tokio::test]
async fn find_blocked_post() {
    let site = WordpressSite::new(OpenWeb { has_local: true });
    let login = BlogLogin {
        user: "sam".to_string(),
        password: "abcd efgh".to_string(),
    };
    let article = Article {
        title: "Sleep well".to_string(),
        html: "<p>Ours do.</p>".to_string(),
        picture: None,
    };
    let wanted = [
        (StatusCode::OK, BlogProblem::Blocked),
        (StatusCode::UNAUTHORIZED, BlogProblem::Login),
        (StatusCode::BAD_GATEWAY, BlogProblem::Silent),
    ];
    for (person, problem) in wanted {
        let home = start_blog(person).await;
        let access = BlogAccess {
            home: &home,
            login: &login,
        };
        let answer = site.save_draft(access, &article).await;
        assert_eq!(answer, Err(problem));
    }
}
