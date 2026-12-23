#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use common::{body_json, test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";

struct Call<'a> {
    method: &'a str,
    path: &'a str,
    body: Option<Value>,
}

async fn send_call(app: &Router, call: Call<'_>) -> (StatusCode, Value) {
    let body = call
        .body
        .map_or_else(Body::empty, |value| Body::from(value.to_string()));
    let request = Request::builder()
        .method(call.method)
        .uri(format!("/api/v1{}", call.path))
        .header("x-api-key", API_KEY)
        .header("content-type", "application/json")
        .body(body)
        .expect("The test request did not build.");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("The app did not answer.");
    let status = response.status();
    let text = body_json(response.into_body()).await;
    (status, text)
}

fn read_id(value: &Value) -> String {
    value["id"]
        .as_str()
        .expect("The answer has no id.")
        .to_string()
}

#[tokio::test]
async fn saves_a_bookmark_in_a_folder() {
    let app = test_app_with_tenant(test_tenant());
    let create = Call {
        method: "POST",
        path: "/folders",
        body: Some(json!({ "name": " Skincare " })),
    };
    let (status, folder) = send_call(&app, create).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(folder["name"], "Skincare");
    let folder_id = read_id(&folder);
    let path = format!("/folders/{folder_id}/bookmarks");
    let draft = json!({ "kind": "shop", "target_id": Uuid::new_v4(), "title": "Glossier" });
    let (status, bookmark) = send_call(
        &app,
        Call {
            method: "POST",
            path: &path,
            body: Some(draft),
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, folders) = send_call(
        &app,
        Call {
            method: "GET",
            path: "/folders",
            body: None,
        },
    )
    .await;
    assert_eq!(folders[0]["bookmark_count"], 1);
    let remove = format!("{path}/{}", read_id(&bookmark));
    let (status, _) = send_call(
        &app,
        Call {
            method: "DELETE",
            path: &remove,
            body: None,
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, rows) = send_call(
        &app,
        Call {
            method: "GET",
            path: &path,
            body: None,
        },
    )
    .await;
    assert_eq!(rows, json!([]));
}

#[tokio::test]
async fn rejects_bad_folders() {
    let app = test_app_with_tenant(test_tenant());
    let empty = Call {
        method: "POST",
        path: "/folders",
        body: Some(json!({ "name": "  " })),
    };
    assert_eq!(send_call(&app, empty).await.0, StatusCode::BAD_REQUEST);
    let path = format!("/folders/{}", Uuid::new_v4());
    let missing = Call {
        method: "DELETE",
        path: &path,
        body: None,
    };
    assert_eq!(send_call(&app, missing).await.0, StatusCode::NOT_FOUND);
}
