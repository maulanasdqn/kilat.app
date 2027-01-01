#[allow(dead_code)]
mod ad_shelf;

use ad_shelf::{connect_shelf, AdShelf, LIST};
use kilat_core::adapter::surreal::SurrealShopRepository;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_list::{ShopFilter, ShopSort};
use kilat_core::domain::shop_port::ShopRepository;

const LAST_PLACE: i32 = 12;

fn build_words(text: &str) -> ListFilter {
    ListFilter {
        search: Some(text.to_string()),
        ..LIST
    }
}

async fn save_shop(shops: &SurrealShopRepository, shelf: &AdShelf, niche: &str) -> Shop {
    let domain = format!("shop{}.example", niche.len());
    let draft = serde_json::from_value(serde_json::json!({
        "source": "shopify", "domain": domain, "name": "Northbeam",
        "currency": "USD", "niches": [niche],
    }));
    let draft = draft.expect("The test shop did not parse.");
    let saved = shops.save_shop(shelf.tenant_id, &draft).await;
    saved.expect("The shop did not save.")
}

async fn save_product(
    shops: &SurrealShopRepository,
    shop: &Shop,
    (title, place): (&str, Option<i32>),
) {
    let draft = ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://{}/{title}", shop.details.domain),
        title: title.into(),
        price: Some(1800),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: Some(shop.details.name.clone()),
        image_url: None,
        description: None,
        sales_rank: place,
        launched_at: None,
        stock: ProductStock::default(),
    };
    let saved = shops.save_shop_product(shop, &draft).await;
    saved.expect("The product did not save.");
}

async fn list_titles(shelf: &AdShelf, (text, sort): (&str, ProductSort)) -> Vec<String> {
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let list = build_words(text);
    let near = shops.list_niche_shops(shelf.tenant_id, &list).await;
    let filter = ProductFilter {
        sort,
        niche_shops: near.expect("The shops did not load."),
        ..ProductFilter::build_default(list)
    };
    let page = shelf.ads.list_products(shelf.tenant_id, &filter).await;
    let page = page.expect("The products did not load.");
    let count = i64::try_from(page.items.len()).expect("The list is too long.");
    assert_eq!(page.total, count);
    let items = page.items.into_iter();
    items.map(|row| row.details.title).collect()
}

async fn list_domains(shelf: &AdShelf, text: &str) -> Vec<String> {
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let reader = ShopReader {
        catalog_id: shelf.tenant_id,
        workspace_id: shelf.tenant_id,
    };
    let filter = ShopFilter {
        list: build_words(text),
        country: None,
        sort: ShopSort::default(),
        niche: None,
        opened_after: None,
        is_tracked_only: false,
        hidden_domains: Vec::new(),
        fit: None,
    };
    let page = shops.list_shops(reader, &filter).await;
    let items = page.expect("The shops did not load.").items.into_iter();
    items.map(|row| row.shop.details.domain).collect()
}

#[tokio::test]
async fn find_shops_by_niche() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let coffee = save_shop(&shops, &shelf, "Coffee").await;
    let steak = save_shop(&shops, &shelf, "Steak knives").await;
    save_product(&shops, &coffee, ("Harbor roast", Some(1))).await;
    save_product(&shops, &coffee, ("Morning blend", Some(2))).await;
    save_product(&shops, &coffee, ("Old poster", Some(LAST_PLACE))).await;
    save_product(&shops, &coffee, ("Plain shirt", None)).await;
    save_product(&shops, &steak, ("Coffee scoop", None)).await;
    for sort in [ProductSort::Climbing, ProductSort::Sold] {
        let titles = list_titles(&shelf, ("coffee", sort)).await;
        assert_eq!(titles, ["Coffee scoop", "Harbor roast", "Morning blend"]);
        assert!(list_titles(&shelf, ("tea", sort)).await.is_empty());
    }
    let named = list_titles(&shelf, ("northbeam", ProductSort::Sold)).await;
    assert_eq!(named[..3], ["Harbor roast", "Morning blend", "Old poster"]);
    assert_eq!(list_domains(&shelf, "coffee").await, ["shop6.example"]);
    assert!(list_domains(&shelf, "tea").await.is_empty());
    let ranked = list_titles(&shelf, ("", ProductSort::Climbing)).await;
    assert_eq!(ranked, ["Harbor roast", "Morning blend", "Old poster"]);
}
