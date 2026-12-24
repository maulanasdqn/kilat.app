use crate::api::brand_types::BrandRequest;
use crate::api::brand_types::FollowedBrand;
use crate::api::client::delete_quiet;
use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::shop_types::FollowAnswer;
use crate::api::shop_types::ShopRow;
use crate::api::shop_types::TrackShopRequest;
use crate::views::paged_list::encode_query_value;

pub async fn save_tracking(id: &str, action: ApiAction) -> Result<ShopRow, ApiError> {
    send_action(&format!("/shops/{id}/tracked"), action).await
}

pub async fn create_tracked_shop(domain: String) -> Result<FollowAnswer, ApiError> {
    send_json("/shops/tracked", &TrackShopRequest { domain }).await
}

pub async fn delete_waiting_shop(domain: &str) -> Result<(), ApiError> {
    let domain = encode_query_value(domain);
    delete_quiet(&format!("/shops/waiting?domain={domain}")).await
}

pub async fn save_follow_name(brand: String) -> Result<(), ApiError> {
    send_quiet("/brands/followed", &BrandRequest { brand }).await
}

pub async fn save_follow(row: &FollowedBrand) -> Result<(), ApiError> {
    if let Some(id) = &row.shop_id {
        return save_tracking(id, ApiAction::Put).await.map(|_| ());
    }
    save_follow_name(row.brand.clone()).await
}

pub async fn delete_follow(row: &FollowedBrand) -> Result<(), ApiError> {
    if let Some(id) = &row.shop_id {
        save_tracking(id, ApiAction::Delete).await?;
    }
    let name = encode_query_value(&row.brand);
    delete_quiet(&format!("/brands/followed?brand={name}")).await
}
