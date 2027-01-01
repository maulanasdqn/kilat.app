#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use common::build_marketing_state;
use common::post_world::{build_product, PostWorld};
use kilat_core::adapter::memory::MemoryMarketingRepository;
use kilat_core::domain::shop::{Shop, ShopDraft};
use serde_json::{json, Value};

async fn load_json(world: &PostWorld, path: &str) -> Value {
    let answer = world.send((Method::GET, path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

fn list_titles(rows: &Value) -> Vec<&str> {
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| row["title"].as_str().unwrap()).collect()
}

struct Shelf {
    world: PostWorld,
    products: Arc<MemoryMarketingRepository>,
}

impl Shelf {
    async fn build() -> Self {
        let products = Arc::new(MemoryMarketingRepository::default());
        let mut marketing = build_marketing_state();
        marketing.repository = products.clone();
        let world = PostWorld::build_from(marketing).await;
        Self { world, products }
    }

    async fn save_best(&self, (shop, title): (&Shop, &str)) {
        self.save_placed((shop, title), Some(1)).await;
    }

    async fn save(&self, names: (&Shop, &str)) {
        self.save_placed(names, None).await;
    }

    async fn save_placed(&self, (shop, title): (&Shop, &str), place: Option<i32>) {
        let mut draft = build_product(title, 9);
        draft.sales_rank = place;
        draft.source_url = format!("https://{}/products/9", shop.details.domain);
        let shops = &self.world.accounts.shops;
        let product = shops.save_shop_product(shop, &draft).await.unwrap();
        self.products.add_shop_product(&product);
    }
}

#[tokio::test]
async fn find_other_products_first() {
    let shelf = Shelf::build().await;
    let world = &shelf.world;
    shelf.save((&world.accounts.shop, "Coffee jar")).await;
    let found = load_json(world, "/search?q=coffee&limit=5").await;
    assert_eq!(list_titles(&found["products"]), ["Coffee jar"]);
    let other = world.accounts.save_shop("harbor.example").await;
    shelf.save((&other, "Coffee mug")).await;
    let found = load_json(world, "/search?q=coffee&limit=5").await;
    assert_eq!(list_titles(&found["products"]), ["Coffee mug"]);
    let page = load_json(world, "/products?q=coffee").await;
    assert_eq!(list_titles(&page["data"]), ["Coffee mug"]);
    let page = load_json(world, "/products").await;
    assert_eq!(page["meta"]["total"], 2);
}

#[tokio::test]
async fn find_products_by_niche() {
    let shelf = Shelf::build().await;
    let world = &shelf.world;
    shelf.save((&world.accounts.shop, "Coffee jar")).await;
    let other = world.accounts.save_shop("harbor.example").await;
    let draft = ShopDraft {
        niches: vec!["Coffee".to_string()],
        ..other.details.clone()
    };
    let shops = &world.accounts.shops;
    let other = shops.save_shop(other.tenant_id, &draft).await.unwrap();
    shelf.save_best((&other, "Morning blend")).await;
    let found = load_json(world, "/search?q=coffee&limit=5").await;
    assert_eq!(list_titles(&found["products"]), ["Morning blend"]);
    assert_eq!(found["shops"][0]["domain"], "harbor.example");
    let page = load_json(world, "/products?q=coffee").await;
    assert_eq!(list_titles(&page["data"]), ["Morning blend"]);
}

#[tokio::test]
async fn find_other_shops_first() {
    let world = PostWorld::build().await;
    world.accounts.save_shop("harbor.example").await;
    let found = load_json(&world, "/search?q=harbor&limit=5").await;
    assert_eq!(found["shops"][0]["domain"], "harbor.example");
    let found = load_json(&world, "/search?q=glow.com&limit=5").await;
    assert_eq!(found["shops"][0]["domain"], "glow.com");
}

#[tokio::test]
async fn write_post_from_product() {
    let world = PostWorld::build().await;
    let post = world
        .create_post(json!({ "angle": "reason", "idea": " " }))
        .await;
    assert_eq!(post["state"], "ready", "{post}");
    let requests = world.writer.requests.lock().unwrap().clone();
    let title = post["product"]["title"].as_str().unwrap();
    let theme = format!("Say why people buy {title}");
    assert_eq!(requests[0].theme, Some(theme));
    let body = json!({ "idea": " " });
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}
