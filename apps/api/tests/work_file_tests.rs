#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{Duration, Utc};
use common::account_world::AccountWorld;
use http_body_util::BodyExt;
use kilat_api::http::build_router;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::work_copy::{build_work_key, WorkCopy, WorkEntry, WorkSource};
use kilat_core::infrastructure::secret_token::build_token_hash;
use tower::ServiceExt;

const CLIP: &str = "videos/moved-a.mp4";

async fn save_copy(world: &AccountWorld, token: &str, days: i64) {
    let words = WorkSource::Text("Fresh beans".to_string());
    let clip = WorkSource::Media {
        key: CLIP.to_string(),
        size: Some(4),
    };
    let entries = [("a/words.txt", words), ("a/1 clip.mp4", clip)];
    let entries = entries.map(|(name, source)| WorkEntry {
        name: name.to_string(),
        source,
    });
    let copy = WorkCopy {
        ends_at: Utc::now() + Duration::days(days),
        entries: entries.to_vec(),
    };
    let object = MediaObject {
        bytes: serde_json::to_vec(&copy).unwrap(),
        content_type: "application/json".to_string(),
    };
    let key = build_work_key(&build_token_hash(token));
    let media = &world.state.marketing.media;
    media.save_object(&key, &object).await.unwrap();
}

async fn load(world: &AccountWorld, token: &str) -> (StatusCode, Option<Vec<u8>>, Option<usize>) {
    let path = format!("/api/v1/move/work/{token}");
    let request = Request::builder().uri(path).body(Body::empty()).unwrap();
    let answer = build_router(world.state.clone()).oneshot(request).await;
    let answer = answer.unwrap();
    let length = answer.headers().get("content-length");
    let length = length.map(|value| value.to_str().unwrap().parse().unwrap());
    let status = answer.status();
    let body = answer.into_body().collect().await.ok();
    (status, body.map(|body| body.to_bytes().to_vec()), length)
}

#[tokio::test]
async fn load_work_with_link() {
    let world = AccountWorld::build().await;
    save_copy(&world, "good", 90).await;
    save_copy(&world, "old", -1).await;
    let clip = MediaObject {
        bytes: b"clip".to_vec(),
        content_type: "video/mp4".to_string(),
    };
    let media = &world.state.marketing.media;
    assert!(load(&world, "good").await.1.is_none());
    media.save_object(CLIP, &clip).await.unwrap();
    let (status, bytes, length) = load(&world, "good").await;
    let bytes = bytes.unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(length, Some(bytes.len()));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("Fresh beans") && text.contains("a/1 clip.mp4"));
    for token in ["old", "wrong"] {
        let (status, bytes, _) = load(&world, token).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let text = String::from_utf8(bytes.unwrap()).unwrap();
        assert!(text.starts_with("This link does not work now."), "{text}");
    }
}
