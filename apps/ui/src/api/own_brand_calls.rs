use serde::de::DeserializeOwned;
use serde_json::json;

use crate::api::account_types::Person;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::own_brand_types::BrandChoice;
use crate::api::own_brand_types::OwnBrands;
use crate::api::word_store::save_word_brand;
use crate::browser::load_page_again;

const PATH: &str = "/account/brands";

pub async fn load_own_brands() -> Result<OwnBrands, ApiError> {
    fetch_json(PATH).await
}

pub async fn load_brand_choice() -> Result<BrandChoice, ApiError> {
    fetch_json(&format!("{PATH}/choice")).await
}

pub async fn save_brand_choice(id: &str) -> Result<(), ApiError> {
    send_quiet(&format!("{PATH}/choice"), &json!({ "id": id })).await
}

async fn send_brand(path: &str) -> Result<(), ApiError> {
    let person = send_json::<_, Person>(path, &()).await?;
    save_word_brand(person.brand.extra_brand_id.as_deref());
    Ok(())
}

pub async fn create_own_brand() -> Result<(), ApiError> {
    send_brand(PATH).await
}

pub async fn open_own_brand(id: &str) -> Result<(), ApiError> {
    send_brand(&format!("{PATH}/{id}/open")).await
}

pub async fn remove_own_brand(id: &str) -> Result<(), ApiError> {
    send_brand(&format!("{PATH}/{id}/remove")).await
}

pub async fn restore_own_brand(id: &str) -> Result<(), ApiError> {
    send_brand(&format!("{PATH}/{id}/restore")).await
}

async fn open_post_brand(post_id: &str) -> Result<(), ApiError> {
    send_brand(&format!("{PATH}/posts/{post_id}")).await
}

pub async fn load_post_part<T: DeserializeOwned>(
    (post_id, path): (&str, &str),
) -> Result<T, ApiError> {
    let found = fetch_json::<T>(path).await;
    let is_missing = matches!(&found, Err(error) if error.is_missing());
    if is_missing && open_post_brand(post_id).await.is_ok() {
        load_page_again().await;
    }
    found
}
