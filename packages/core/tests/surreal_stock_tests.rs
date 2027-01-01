mod brand_world;

use brand_world::BrandWorld;
use chrono::Utc;
use kilat_core::adapter::surreal::{SurrealMarketingRepository, SurrealShopRepository};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::{Product, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{Shop, ShopDraft};
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use kilat_core::domain::shop_port::{ProductStockRepository, ShopRepository};
use serde_json::json;
use uuid::Uuid;

struct StockWorld {
    brands: BrandWorld,
    shops: SurrealShopRepository,
    shop: Shop,
}

impl StockWorld {
    async fn build() -> Option<Self> {
        let brands = BrandWorld::build().await?;
        let shops = SurrealShopRepository::new(brands.store.clone());
        let shop: ShopDraft = serde_json::from_value(json!({
            "source": "shopify", "domain": "glow.com", "name": "Old Pine", "currency": "USD",
        }))
        .expect("The shop is not valid.");
        let shop = shops.save_shop(Uuid::new_v4(), &shop).await;
        Some(Self {
            shop: shop.expect("The shop was not saved."),
            brands,
            shops,
        })
    }

    async fn save(&self, (handle, rank): (&str, i32), price: i64, stock: ProductStock) -> Product {
        let draft: ProductDraft = serde_json::from_value(json!({
            "source": "shopify", "source_url": format!("https://glow.com/products/{handle}"),
            "title": handle, "price": price, "currency": "USD", "sales_rank": rank,
        }))
        .expect("The product is not valid.");
        let draft = ProductDraft { stock, ..draft };
        let saved = self.shops.save_shop_product(&self.shop, &draft).await;
        saved.expect("The product was not saved.")
    }

    async fn count_drops(&self) -> usize {
        let ids = [self.shop.id];
        let drops = self.shops.list_price_drops(&ids, Utc::now());
        let drops = drops.await.expect("The prices were not read.");
        drops[0].count
    }
}

fn build_stock(is_sold_out: bool, lowest: i64) -> ProductStock {
    ProductStock {
        is_sold_out,
        has_more_prices: true,
        lowest_price: Some(lowest),
    }
}

#[tokio::test]
async fn sort_sold_out_last() {
    let Some(world) = StockWorld::build().await else {
        return;
    };
    let sold = world.save(("sold", 1), 1_400, build_stock(true, 1_400));
    assert_eq!(sold.await.details.stock, build_stock(true, 1_400));
    let old = ProductStock::default();
    world.save(("open", 2), 1_400, old).await;
    world.save(("last", 3), 1_400, old).await;
    let filter = ShopProductFilter {
        list: ListFilter {
            source: None,
            search: None,
            page: 1,
            per_page: 10,
        },
        sort: ShopProductSort::Open,
        since: None,
        has_all_colors: false,
    };
    let page = world.shops.list_shop_products(&world.shop, &filter).await;
    let page = page.expect("The products were not read.");
    let titles: Vec<String> = page
        .items
        .into_iter()
        .map(|row| row.details.title)
        .collect();
    assert_eq!(titles, ["open", "last", "sold"]);
}

#[tokio::test]
async fn count_only_true_drops() {
    let Some(world) = StockWorld::build().await else {
        return;
    };
    let old = ProductStock::default();
    world.save(("old", 1), 2_500, old).await;
    world.save(("old", 1), 2_100, build_stock(false, 400)).await;
    assert_eq!(world.count_drops().await, 0);
    world
        .save(("size", 2), 2_100, build_stock(false, 400))
        .await;
    let size = world.save(("size", 2), 400, build_stock(false, 400)).await;
    assert_eq!(world.count_drops().await, 0);
    let rows = SurrealMarketingRepository::new(world.brands.store.clone());
    let rows = rows.list_snapshots(world.shop.tenant_id, size.id).await;
    let rows = rows.expect("The old prices were not read.");
    assert!(rows.iter().all(|row| row.lowest_price == Some(400)));
    world.save(("size", 2), 300, build_stock(false, 300)).await;
    assert_eq!(world.count_drops().await, 1);
}

#[tokio::test]
async fn save_read_stock() {
    let Some(world) = StockWorld::build().await else {
        return;
    };
    let old = ProductStock::default();
    let saved = world.save(("open", 1), 1_400, old).await;
    let products = SurrealMarketingRepository::new(world.brands.store.clone());
    let tenant_id = world.shop.tenant_id;
    for (owner, is_sold_out) in [
        (tenant_id, true),
        (Uuid::new_v4(), true),
        (tenant_id, false),
    ] {
        let call = world.shops.save_sold_out((owner, saved.id), is_sold_out);
        call.await.expect("The stock was not saved.");
        let found = products.find_product(tenant_id, saved.id).await;
        let found = found.expect("The product was not read.");
        let found = found.expect("The product is missing.");
        assert_eq!(found.details.stock.is_sold_out, is_sold_out);
        assert_eq!(found.updated_at, saved.updated_at);
    }
}

#[tokio::test]
async fn save_stock_return() {
    let Some(world) = StockWorld::build().await else {
        return;
    };
    let sold = world
        .save(("house", 1), 1_400, build_stock(true, 1_400))
        .await;
    assert_eq!(sold.back, None);
    let earlier = "UPDATE type::record('products', <uuid>$id) SET sold_out_at = time::now() - 12d";
    let moved = world
        .brands
        .store
        .run(earlier, json!({ "id": sold.id }))
        .await;
    moved.expect("The sold out day was not moved.");
    let open = world
        .save(("house", 1), 1_400, ProductStock::default())
        .await;
    let back = open.back.expect("The product is not back.");
    assert_eq!(back.sold_days, 12);
    let again = world
        .save(("house", 1), 1_400, ProductStock::default())
        .await;
    assert_eq!(again.back, Some(back));
    let short = world
        .save(("short", 2), 1_400, build_stock(true, 1_400))
        .await;
    assert_eq!(short.back, None);
    let short = world
        .save(("short", 2), 1_400, ProductStock::default())
        .await;
    assert_eq!(short.back, None);
}
