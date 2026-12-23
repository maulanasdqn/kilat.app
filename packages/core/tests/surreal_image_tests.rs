use kilat_core::adapter::surreal::{SurrealConfig, SurrealMarketingRepository, SurrealStore};
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::media::ImageOwner;
use kilat_core::domain::media_port::ImageIndex;
use uuid::Uuid;

const IMAGE_ROWS: i64 = 10;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

fn build_product(image_url: Option<&str>) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: "https://shop.test/serum".into(),
        title: "Serum".into(),
        price: Some(1000),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: None,
        image_url: image_url.map(Into::into),
        description: None,
        sales_rank: None,
        launched_at: None,
    }
}

#[tokio::test]
async fn image_index_tracks_saved_keys() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repository = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let first = build_product(Some("https://cdn.test/a.jpg"));
    repository
        .save_product(tenant_id, &first)
        .await
        .expect("The save failed.");
    let targets = repository
        .list_unsaved_images(tenant_id, IMAGE_ROWS)
        .await
        .expect("The list failed.");
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].kind, ImageOwner::Product);
    repository
        .save_image_key(&targets[0], "images/x")
        .await
        .expect("The key did not save.");
    repository
        .save_product(tenant_id, &first)
        .await
        .expect("The save failed.");
    let unsaved = repository
        .list_unsaved_images(tenant_id, IMAGE_ROWS)
        .await
        .expect("The list failed.");
    assert!(unsaved.is_empty(), "The same image link must keep its key.");
    let changed = build_product(Some("https://cdn.test/b.jpg"));
    repository
        .save_product(tenant_id, &changed)
        .await
        .expect("The save failed.");
    let unsaved = repository
        .list_unsaved_images(tenant_id, IMAGE_ROWS)
        .await
        .expect("The list failed.");
    assert_eq!(unsaved.len(), 1, "A new image link must clear the key.");
}
