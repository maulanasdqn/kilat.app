#![allow(clippy::unwrap_used)]

use std::collections::HashMap;

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use kilat_core::domain::buyer_question::QuestionTopic;
use kilat_core::domain::question_port::CommentReader;
use kilat_sources::youtube::YoutubeReader;
use serde_json::{json, Value};

type Fields = Query<HashMap<String, String>>;

fn build_video(id: &str, channel: &str) -> Value {
    json!({ "id": id, "snippet": {
        "title": format!("Title {id}"), "description": "About beans",
        "channelId": channel, "channelTitle": format!("Name {channel}")
    } })
}

async fn list_found(headers: HeaderMap, Query(fields): Fields) -> Result<Json<Value>, StatusCode> {
    if headers["x-goog-api-key"] != "secret" || fields.contains_key("key") {
        return Err(StatusCode::FORBIDDEN);
    }
    assert_eq!(
        (fields["q"].as_str(), fields["regionCode"].as_str()),
        ("coffee beans", "US")
    );
    let ids = ["one", "two", "off"];
    let items = ids.map(|id| json!({ "id": { "videoId": id } }));
    Ok(Json(json!({ "items": items })))
}

async fn list_videos(Query(fields): Fields) -> Json<Value> {
    assert_eq!(fields["id"], "one,two,off");
    let items = [("one", "a"), ("two", "b"), ("off", "a")];
    Json(json!({ "items": items.map(|(id, channel)| build_video(id, channel)) }))
}

async fn list_channels(Query(fields): Fields) -> Json<Value> {
    assert_eq!(fields["id"], "a,b");
    Json(json!({ "items": [
        { "id": "a", "statistics": { "subscriberCount": "120000" } },
        { "id": "b", "statistics": { "hiddenSubscriberCount": true } }
    ] }))
}

async fn list_comments(Query(fields): Fields) -> Result<Json<Value>, StatusCode> {
    let id = &fields["videoId"];
    if id == "off" {
        return Err(StatusCode::FORBIDDEN);
    }
    let comment = json!({ "id": format!("{id}-1"), "snippet": { "textDisplay": "Which grind?" } });
    Ok(Json(
        json!({ "items": [{ "snippet": { "topLevelComment": comment } }] }),
    ))
}

async fn list_known(Query(fields): Fields) -> Json<Value> {
    assert_eq!(
        (fields["part"].as_str(), fields["id"].as_str()),
        ("id", "a,b.c")
    );
    Json(json!({ "items": [{ "id": "b.c" }] }))
}

async fn start_reader(api_key: &str) -> YoutubeReader {
    let app = Router::new()
        .route("/search", get(list_found))
        .route("/videos", get(list_videos))
        .route("/channels", get(list_channels))
        .route("/comments", get(list_known))
        .route("/commentThreads", get(list_comments));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    YoutubeReader::new(base_url, api_key.to_string())
}

fn build_topic() -> QuestionTopic {
    QuestionTopic {
        word: "coffee beans".to_string(),
        country: "US".to_string(),
    }
}

#[tokio::test]
async fn read_comments_of_videos() {
    let reader = start_reader("secret").await;
    let videos = reader.read_comments(&build_topic()).await.unwrap();
    assert_eq!(
        videos.len(),
        2,
        "A video with closed comments has no place here."
    );
    assert_eq!(videos[0].followers, Some(120_000));
    assert_eq!(videos[1].followers, None);
    assert_eq!(videos[1].channel, "Name b");
    let comment = &videos[0].comments[0];
    assert_eq!(comment.link, "https://www.youtube.com/watch?v=one&lc=one-1");
    assert_eq!(comment.text, "Which grind?");
}

#[tokio::test]
async fn hide_key_in_error() {
    let reader = start_reader("other-key").await;
    let error = reader.read_comments(&build_topic()).await.unwrap_err();
    let text = format!("{error:?}");
    assert!(
        text.contains("403") && !text.contains("other-key"),
        "{text}"
    );
}

#[tokio::test]
async fn list_comments_that_exist() {
    let reader = start_reader("secret").await;
    let links = ["a", "b.c"].map(|id| format!("https://www.youtube.com/watch?v=one&lc={id}"));
    let open = reader.list_open_comments(&links).await.unwrap();
    assert_eq!(open, links[1..]);
}
