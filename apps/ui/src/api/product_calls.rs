use serde::Deserialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::post_types::PostProduct;
use crate::views::paged_list::encode_query_value;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ProductChoices {
    pub products: Vec<PostProduct>,
    pub total: i64,
    pub count: i64,
    pub shop_count: i64,
    pub website: String,
}

impl ProductChoices {
    pub fn has_more(&self) -> bool {
        i64::try_from(self.products.len()).is_ok_and(|shown| shown < self.total)
    }

    #[must_use]
    pub fn join_page(mut self, next: Self) -> Self {
        for product in next.products {
            if !self.products.iter().any(|known| known.id == product.id) {
                self.products.push(product);
            }
        }
        self
    }
}

pub async fn load_choices(search: &str, page: i64) -> Result<ProductChoices, ApiError> {
    let text = encode_query_value(search.trim());
    fetch_json(&format!("/posts/products/list?q={text}&page={page}")).await
}

pub async fn save_product_link(link: &str) -> Result<PostProduct, ApiError> {
    send_json("/posts/products/link", &json!({ "link": link.trim() })).await
}
