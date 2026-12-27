use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::{Product, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_core::domain::product_place::ProductMove;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{Shop, ShopDraft};
use kilat_core::domain::shop_port::ShopRepository;
use serde_json::json;
use uuid::Uuid;

const PLACES: i32 = 12;
const LIST: ListFilter = ListFilter {
    source: None,
    search: None,
    page: 1,
    per_page: 25,
};

struct PlaceShelf {
    store: SurrealStore,
    tenant_id: Uuid,
}

async fn connect_shelf() -> Option<PlaceShelf> {
    let config = SurrealConfig {
        url: std::env::var("KILAT_TEST_SURREAL_URL").ok()?,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(PlaceShelf {
        store: store.expect("SurrealDB did not connect."),
        tenant_id: Uuid::new_v4(),
    })
}

struct Placed<'a> {
    name: String,
    place: i32,
    launched_at: DateTime<Utc>,
    shop: &'a Shop,
}

async fn save_placed(shelf: &PlaceShelf, placed: Placed<'_>) -> Product {
    let domain = &placed.shop.details.domain;
    let draft = ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://{domain}/products/{}", placed.name),
        title: placed.name,
        price: Some(1800),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: Some(placed.shop.details.name.clone()),
        image_url: None,
        description: None,
        sales_rank: Some(placed.place),
        launched_at: Some(placed.launched_at),
        stock: ProductStock::default(),
    };
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let saved = shops.save_shop_product(placed.shop, &draft).await;
    saved.expect("The product did not save.")
}

async fn save_day(shelf: &PlaceShelf, shop: &Shop, places: &[i32]) {
    let launched_at = Utc::now() - Duration::days(400);
    for (index, place) in places.iter().enumerate() {
        let item = Placed {
            name: format!("item-{index}"),
            place: *place,
            launched_at,
            shop,
        };
        save_placed(shelf, item).await;
    }
}

async fn create_shop(shelf: &PlaceShelf, domain: &str) -> Shop {
    let draft: ShopDraft = serde_json::from_value(serde_json::json!({
        "source": "shopify", "domain": domain, "name": domain, "currency": "USD",
    }))
    .expect("The test shop did not parse.");
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let saved = shops.save_shop(shelf.tenant_id, &draft).await;
    saved.expect("The shop did not save.")
}

async fn update_rows(shelf: &PlaceShelf, query: &str) {
    let changed = shelf.store.run(query, json!({})).await;
    changed.expect("The rows did not change.");
}

async fn move_back_days(shelf: &PlaceShelf) {
    for change in [
        "UPDATE product_snapshots SET captured_at = captured_at - 3d",
        "UPDATE products SET created_at = created_at - 40d",
        "UPDATE shops SET created_at = created_at - 50d",
    ] {
        update_rows(shelf, change).await;
    }
}

async fn list_climbing(shelf: &PlaceShelf) -> Vec<(String, Option<ProductMove>)> {
    let filter = ProductFilter {
        sort: ProductSort::Climbing,
        ..ProductFilter::build_default(LIST)
    };
    let products = SurrealMarketingRepository::new(shelf.store.clone());
    let page = products.list_products(shelf.tenant_id, &filter).await;
    let items = page.expect("The products did not load.").items;
    let read = |row: Product| (row.details.title, row.place_move);
    items.into_iter().map(read).collect()
}

#[tokio::test]
async fn list_products_that_climb() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let shop = create_shop(&shelf, "harbor.example").await;
    let before: Vec<i32> = (1..=PLACES).collect();
    save_day(&shelf, &shop, &before).await;
    let first_day = list_climbing(&shelf).await;
    assert_eq!(first_day[0], ("item-0".to_string(), None));
    move_back_days(&shelf).await;
    let mut today = before.clone();
    today.swap(2, 11);
    save_day(&shelf, &shop, &today).await;
    let fresh = Placed {
        name: "fresh".into(),
        place: 5,
        launched_at: Utc::now() - Duration::days(2),
        shop: &shop,
    };
    save_placed(&shelf, fresh).await;
    let expected = [
        ("item-11", ProductMove::Climbed { from: 12, to: 3 }),
        ("fresh", ProductMove::New { place: 5 }),
    ];
    let mut found = list_climbing(&shelf).await;
    found.sort_by(|left, right| right.0.cmp(&left.0));
    let expected = expected.map(|(name, change)| (name.to_string(), Some(change)));
    assert_eq!(found, expected);
}

#[tokio::test]
async fn hide_small_shops() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let shop = create_shop(&shelf, "tiny.example").await;
    save_day(&shelf, &shop, &[1, 2, 3]).await;
    move_back_days(&shelf).await;
    save_day(&shelf, &shop, &[3, 2, 1]).await;
    let found = list_climbing(&shelf).await;
    assert!(found.iter().all(|(_, change)| change.is_none()));
    assert_eq!(found[0].0, "item-2");
}

#[tokio::test]
async fn hide_old_reads() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let shop = create_shop(&shelf, "harbor.example").await;
    let before: Vec<i32> = (1..=PLACES).collect();
    save_day(&shelf, &shop, &before).await;
    move_back_days(&shelf).await;
    let after: Vec<i32> = before.iter().rev().copied().collect();
    save_day(&shelf, &shop, &after).await;
    assert_eq!(list_climbing(&shelf).await.len(), 6);
    let change = "UPDATE products SET updated_at = updated_at - 9d";
    update_rows(&shelf, change).await;
    let found = list_climbing(&shelf).await;
    assert!(found.iter().all(|(_, change)| change.is_none()));
}
