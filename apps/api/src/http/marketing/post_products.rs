use std::cmp::Reverse;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::brand_subject::BrandSubject;
use kilat_core::domain::key_words::{count_key_matches, list_key_words};
use kilat_core::domain::marketing::Product;
use kilat_core::domain::post::{PostProduct, MAX_IDEA};
use kilat_core::domain::product_type::find_types;
use kilat_core::domain::shop::ShopReader;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::boards::added_ads::find_open_ad;
use super::own_items::load_own_items;
use super::post_subject::load_brand_pictures;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const SHOWN_PRODUCTS: usize = 20;
pub const PRODUCT_EMPTY: &str = "Add one picture and one sentence about your product.";
const TITLE_WEIGHT: usize = 2;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct OwnProductQuery {
    pub ad_id: Option<Uuid>,
    pub text: Option<String>,
    pub product_id: Option<Uuid>,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct OwnProducts {
    pub is_reading: bool,
    pub products: Vec<PostProduct>,
    pub count: usize,
    pub subject: BrandSubject,
}

pub fn build_post_product(product: &Product) -> PostProduct {
    let details = &product.details;
    PostProduct {
        id: Some(product.id),
        title: details.title.clone(),
        price: details.price,
        currency: details.currency.clone(),
        description: details.description.clone().unwrap_or_default(),
        image_url: details.image_url.clone(),
        image_key: product.image_key.clone().filter(|key| !key.is_empty()),
        photos: Vec::new(),
        link: Some(details.source_url.clone()),
        choices: None,
        price_read_at: Some(product.updated_at),
        launched_at: details.launched_at,
        stock: details.stock,
    }
}

pub async fn load_own_products(state: &AppState, reader: ShopReader) -> ApiResult<OwnProducts> {
    let own = load_own_items(state, reader).await?;
    Ok(OwnProducts {
        is_reading: own.is_reading,
        count: own.items.len(),
        products: own.items.iter().map(build_post_product).collect(),
        subject: own.subject,
    })
}

fn count_fit(product: &PostProduct, types: &[String], words: &[String]) -> usize {
    let count_types = |text: &str| {
        let found = find_types(text);
        let shared = types.iter().filter(|name| found.contains(&name.as_str()));
        shared.count()
    };
    let in_title = if types.is_empty() {
        0
    } else {
        count_types(&product.title)
    };
    let in_text = if types.is_empty() {
        0
    } else {
        count_types(&product.description)
    };
    let shared = count_key_matches(&product.title, words);
    (in_title + shared) * TITLE_WEIGHT + in_text
}

pub fn sort_products(products: &mut [PostProduct], (types, text): (&[String], &str)) {
    let text_types = find_types(text).into_iter().map(str::to_string);
    let types: Vec<String> = types.iter().cloned().chain(text_types).collect();
    let words = list_key_words(text);
    products.sort_by_cached_key(|product| {
        let fit = count_fit(product, &types, &words);
        (product.stock.is_sold_out, Reverse(fit))
    });
}

impl OwnProducts {
    pub fn remove_sold_out(&mut self, wanted: Option<Uuid>) {
        let is_wanted = |product: &PostProduct| wanted.is_some() && product.id == wanted;
        self.products
            .retain(|product| !product.stock.is_sold_out || is_wanted(product));
    }

    pub fn select_product(&mut self, id: Option<Uuid>) {
        let mut rows = self.products.iter();
        let place = rows.position(|product| id.is_some() && product.id == id);
        if let Some(place) = place {
            self.products[..=place].rotate_right(1);
        }
    }
}

#[utoipa::path(get, path = "/api/v1/posts/products", tag = "Posts", security(("api_key" = [])),
    params(OwnProductQuery), responses((status = 200, body = OwnProducts)))]
pub async fn list_own_products(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<OwnProductQuery>,
) -> ApiResult<Json<OwnProducts>> {
    let reader = member.build_reader()?;
    let mut own = load_own_products(&state, reader).await?;
    let ad = match query.ad_id {
        Some(id) => find_open_ad(&state, reader, id).await?,
        None => None,
    };
    let types = ad.map(|ad| ad.product_types).unwrap_or_default();
    let text = format_short_text(query.text.as_deref().unwrap_or_default(), MAX_IDEA);
    sort_products(&mut own.products, (&types, &text));
    own.select_product(query.product_id);
    if own.products.iter().all(|product| product.stock.is_sold_out) {
        own.remove_sold_out(query.product_id);
    }
    own.products.truncate(SHOWN_PRODUCTS);
    if own.products.is_empty() && state.marketing.posts.service.is_some() {
        let choices = load_brand_pictures(&state, (member.workspace_id, &own.subject));
        own.subject.choices = choices.await?;
    }
    Ok(Json(own))
}
