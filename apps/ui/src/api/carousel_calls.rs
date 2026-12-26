use serde_json::json;

use crate::api::carousel_types::Card;
use crate::api::carousel_types::CardsAnswer;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;

pub async fn create_carousel(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/carousel"), &json!({})).await
}

pub async fn find_carousel_copy(id: &str) -> Result<Option<Post>, ApiError> {
    fetch_json(&format!("/posts/{id}/carousel/copy")).await
}

pub async fn create_carousel_copy(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/carousel/copy"), &json!({})).await
}

pub async fn save_cards(
    id: &str,
    (cards, proof): (&[Card], Option<&ClaimRequest>),
) -> Result<CardsAnswer, ApiError> {
    let body = json!({ "cards": cards, "proof": proof });
    update_json(&format!("/posts/{id}/carousel"), &body).await
}

pub async fn create_new_look(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/carousel/look"), &json!({})).await
}

pub async fn save_carousel_use(id: &str, is_used: bool) -> Result<Post, ApiError> {
    let path = format!("/posts/{id}/carousel/use");
    update_json(&path, &json!({ "is_used": is_used })).await
}
