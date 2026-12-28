#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use kilat_core::adapter::surreal::{SurrealMarketingRepository, SurrealShopRepository};
use kilat_core::domain::list_page::{ItemPage, ListFilter};
use kilat_core::domain::marketing::{Product, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::shop::Shop;
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use kilat_core::domain::shop_port::{ProductColorRepository, ShopRepository};
use serde_json::json;
use uuid::Uuid;

struct ColorWorld {
    marketing: SurrealMarketingRepository,
    shops: SurrealShopRepository,
    shop: Shop,
}

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}

fn list_handles(page: &ItemPage<Product>) -> Vec<&str> {
    let urls = page.items.iter().map(|row| row.details.source_url.as_str());
    urls.filter_map(|url| url.rsplit('/').next()).collect()
}

impl ColorWorld {
    async fn build() -> Option<Self> {
        let store = BrandWorld::build().await?.store.clone();
        let shops = SurrealShopRepository::new(store.clone());
        let draft = json!({ "source": "shopify", "domain": "wool.example", "name": "Wool", "currency": "USD" });
        let draft = serde_json::from_value(draft).unwrap();
        Some(Self {
            shop: shops.save_shop(Uuid::new_v4(), &draft).await.unwrap(),
            marketing: SurrealMarketingRepository::new(store),
            shops,
        })
    }

    async fn save(&self, (handle, title): (&str, &str), (rank, price): (i32, i64)) -> Product {
        let draft: ProductDraft = serde_json::from_value(json!({
            "source": "shopify", "source_url": format!("https://wool.example/products/{handle}"),
            "title": title, "price": price, "currency": "USD", "sales_rank": rank,
        }))
        .unwrap();
        let saved = self.shops.save_shop_product(&self.shop, &draft).await;
        saved.unwrap()
    }

    async fn save_all(&self, ranks: [i32; 3]) {
        self.save(("navy", "Sweater"), (ranks[0], 6_400)).await;
        self.save(("red", "Sweater"), (ranks[1], 5_800)).await;
        self.save(("green", "Sweater"), (ranks[2], 6_400)).await;
        self.save(("hat", "Hat"), (2, 2_000)).await;
        self.shops.save_colors(&self.shop).await.unwrap();
    }

    async fn list_all(&self) -> ItemPage<Product> {
        let filter = ProductFilter::build_default(build_list());
        let page = self.marketing.list_products(self.shop.tenant_id, &filter);
        page.await.unwrap()
    }

    async fn list_shop(&self, has_all_colors: bool) -> ItemPage<Product> {
        let filter = ShopProductFilter {
            list: build_list(),
            sort: ShopProductSort::Rank,
            since: None,
            has_all_colors,
        };
        let page = self.shops.list_shop_products(&self.shop, &filter);
        page.await.unwrap()
    }
}

#[tokio::test]
async fn show_one_color_row() {
    let Some(world) = ColorWorld::build().await else {
        return;
    };
    world.save(("navy", "Sweater"), (5, 6_400)).await;
    world.save(("red", "Sweater"), (3, 5_800)).await;
    assert_eq!(world.list_all().await.total, 2);
    world.save_all([5, 3, 4]).await;
    assert_eq!(world.list_all().await.total, 2);
    let page = world.list_shop(false).await;
    assert_eq!(list_handles(&page), ["hat", "red"]);
    assert_eq!(page.items[0].colors.color_count, None);
    assert_eq!(page.items[1].colors.color_count, Some(3));
    assert_eq!(page.items[1].colors.from_price, Some(5_800));
    let page = world.list_shop(true).await;
    assert_eq!(list_handles(&page), ["hat", "red", "green", "navy"]);
}

#[tokio::test]
async fn list_colors_of_product() {
    let Some(world) = ColorWorld::build().await else {
        return;
    };
    world.save_all([5, 3, 4]).await;
    world.save_all([1, 3, 4]).await;
    let page = world.list_shop(false).await;
    assert_eq!(list_handles(&page), ["navy", "hat"]);
    let items = world.shops.list_other_colors(&page.items[0]).await.unwrap();
    let others = ItemPage { items, total: 2 };
    assert_eq!(list_handles(&others), ["red", "green"]);
    let items = world.shops.list_other_colors(&others.items[1]).await;
    let others = ItemPage {
        items: items.unwrap(),
        total: 2,
    };
    assert_eq!(list_handles(&others), ["navy", "red"]);
    let items = world.shops.list_other_colors(&page.items[1]).await;
    assert!(items.unwrap().is_empty());
}
