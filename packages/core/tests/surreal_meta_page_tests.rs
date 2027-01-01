use kilat_core::adapter::surreal::{SurrealConfig, SurrealShopRepository, SurrealStore};
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect. Check KILAT_TEST_SURREAL_URL."))
}

#[tokio::test]
async fn save_and_find_page() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let missing = shops.find_meta_page("drinkolipop").await;
    assert_eq!(missing.expect("the find must work"), None);
    shops
        .save_meta_page("drinkolipop", "1")
        .await
        .expect("the save must work");
    shops
        .save_meta_page("drinkolipop", "162352551085006")
        .await
        .expect("the save must work");
    let found = shops
        .find_meta_page("drinkolipop")
        .await
        .expect("the find must work");
    assert_eq!(found.as_deref(), Some("162352551085006"));
}
