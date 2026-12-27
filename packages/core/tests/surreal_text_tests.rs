mod ad_shelf;

use ad_shelf::{build_ad, build_running, connect_shelf, AdShelf, LIST};
use kilat_core::adapter::surreal::{save_missing_texts, save_missing_types, SurrealShopRepository};
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{ShopDraft, ShopReader};
use kilat_core::domain::shop_list::{ShopFilter, ShopSort};
use kilat_core::domain::shop_port::ShopRepository;

const WORDS: [&str; 5] = ["cafe", "CAFÉ", "Cafe\u{301}", "roesterei", "rosterei"];

fn build_words(text: &str) -> ListFilter {
    ListFilter {
        search: Some(text.to_string()),
        ..LIST
    }
}

async fn save_three(shelf: &AdShelf) {
    shelf
        .save(&build_ad("Café Rösterei", 1, "Crème fraîche"))
        .await;
    let product = ProductDraft {
        source: "shopify".into(),
        source_url: "https://cafe.example/creme".into(),
        title: "Café crème".into(),
        price: Some(1800),
        currency: "EUR".into(),
        sold_count: None,
        rating: None,
        shop_name: Some("Rösterei Süd".into()),
        image_url: None,
        description: None,
        sales_rank: None,
        launched_at: None,
        stock: ProductStock::default(),
    };
    let saved = shelf.ads.save_product(shelf.tenant_id, &product).await;
    saved.expect("The product did not save.");
    let shop: ShopDraft = serde_json::from_value(serde_json::json!({
        "source": "shopify", "domain": "cafe.example", "name": "Café Rösterei",
        "currency": "EUR", "niches": [],
    }))
    .expect("The test shop did not parse.");
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let saved = shops.save_shop(shelf.tenant_id, &shop).await;
    saved.expect("The shop did not save.");
}

async fn count_found(shelf: &AdShelf, word: &str) -> [i64; 3] {
    let ads = AdFilter {
        list: build_words(word),
        ..build_running()
    };
    let products = ProductFilter::build_default(build_words(word));
    let products = shelf.ads.list_products(shelf.tenant_id, &products).await;
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let reader = ShopReader {
        catalog_id: shelf.tenant_id,
        workspace_id: shelf.tenant_id,
    };
    let filter = ShopFilter {
        list: build_words(word),
        country: None,
        sort: ShopSort::default(),
        niche: None,
        opened_after: None,
        is_tracked_only: false,
        hidden_domains: Vec::new(),
        fit: None,
    };
    let shops = shops.list_shops(reader, &filter).await;
    [
        shelf.list(ads).await.total,
        products.expect("The products did not load.").total,
        shops.expect("The shops did not load.").total,
    ]
}

#[tokio::test]
async fn find_words_without_accents() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_three(&shelf).await;
    for word in WORDS {
        assert_eq!(count_found(&shelf, word).await, [1, 1, 1], "{word}");
    }
    assert_eq!(count_found(&shelf, "tea").await, [0, 0, 0]);
}

#[tokio::test]
async fn save_old_row_texts() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_three(&shelf).await;
    for change in [
        "UPDATE ads SET types_version = 1, search_text = NONE, found_words = ['müsli']",
        "UPDATE products UNSET title_text, shop_text",
        "UPDATE shops UNSET search_text",
    ] {
        shelf.update(change).await;
    }
    assert_eq!(count_found(&shelf, "cafe").await, [0, 0, 0]);
    let ads = save_missing_types(&shelf.store).await;
    assert_eq!(ads.expect("The ads did not save."), 1);
    let texts = save_missing_texts(&shelf.store).await;
    assert_eq!(texts.expect("The texts did not save."), 2);
    assert_eq!(count_found(&shelf, "cafe").await, [1, 1, 1]);
    assert_eq!(count_found(&shelf, "musli").await, [1, 0, 0]);
    let again = save_missing_texts(&shelf.store).await;
    assert_eq!(again.expect("The texts did not save."), 0);
}
