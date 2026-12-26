use serde::Deserialize;
use serde_json::json;
use serde_json::Value;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostRequest;
use crate::api::post_types::PostWords;

#[derive(Deserialize)]
struct LeftWords {
    words: Vec<String>,
}

pub async fn create_post(request: &PostRequest) -> Result<Post, ApiError> {
    send_json("/posts", request).await
}

pub async fn list_left_words(id: &str) -> Result<Vec<String>, ApiError> {
    let found: LeftWords = fetch_json(&format!("/posts/{id}/left-words")).await?;
    Ok(found.words)
}

pub async fn save_post_words(
    id: &str,
    (words, is_same_change): (&PostWords, bool),
) -> Result<Post, ApiError> {
    let body = json!({
        "first_line": words.first_line,
        "text": words.text,
        "last_line": words.last_line,
        "is_same_change": is_same_change,
    });
    update_json(&format!("/posts/{id}/words"), &body).await
}

pub async fn start_change(
    id: &str,
    (change, wish): (PostChange, Option<String>),
) -> Result<Post, ApiError> {
    let path = format!("/posts/{id}/changes");
    send_json(&path, &json!({ "change": change, "wish": wish })).await
}

pub async fn save_post_product(id: &str, own: &PostRequest) -> Result<Post, ApiError> {
    let body = json!({ "product_text": own.product_text, "image_key": own.image_key,
        "has_no_price": own.has_no_price });
    send_json(&format!("/posts/{id}/product"), &body).await
}

pub async fn create_short_words(id: &str, place: PostPlace) -> Result<Post, ApiError> {
    let path = format!("/posts/{id}/places/{}/short", place.get_key());
    send_json(&path, &Value::Null).await
}

pub async fn save_place_words(
    id: &str,
    (place, text): (PostPlace, &str),
) -> Result<Post, ApiError> {
    let path = format!("/posts/{id}/places/{}/words", place.get_key());
    update_json(&path, &json!({ "text": text })).await
}

pub async fn restore_words(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/before"), &Value::Null).await
}

pub async fn read_post_price(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/price"), &Value::Null).await
}

pub async fn save_claim(id: &str, request: &ClaimRequest) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/claims"), request).await
}

pub async fn save_used(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/used"), &Value::Null).await
}

pub async fn delete_post(id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("/posts/{id}")).await
}
