mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use kilat_core::adapter::surreal::SurrealShopRepository;
use kilat_core::domain::brand_wait::{BrandWait, BrandWaitRepository};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::mail_choice::{MailChoiceRepository, MailKind, WeekTurn};
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::shop::{Shop, ShopDraft};
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

const CONFIRM: &str = "UPDATE people SET confirmed_at = time::now() WHERE $id";
const OLD_DROPS: &str = "UPDATE products SET drop.at = time::now() - 8d WHERE $id AND drop";

async fn take_turn(world: &BrandWorld, turn: WeekTurn) -> Option<Vec<String>> {
    let taken = world.accounts.take_week_turn(turn).await;
    taken.expect("The turn was not taken.")
}

#[tokio::test]
async fn take_each_week_once() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let (person_id, workspace_id) = (Uuid::new_v4(), Uuid::new_v4());
    let build = |day| WeekTurn {
        person_id,
        workspace_id,
        monday: NaiveDate::from_ymd_opt(2026, 12, day).expect("The day is not valid."),
    };
    let first = build(21);
    let turns = [take_turn(&world, first), take_turn(&world, first)];
    let taken = futures_util::future::join_all(turns).await;
    assert_eq!(taken.iter().flatten().count(), 1);
    let keys = ["new:a1".to_string()];
    let saved = world.accounts.save_week_keys(first, &keys).await;
    saved.expect("The keys were not saved.");
    assert_eq!(take_turn(&world, first).await, None);
    let next = take_turn(&world, build(28)).await;
    assert_eq!(next.as_deref(), Some(keys.as_slice()));
    let restore = async |turn| {
        let restored = world.accounts.restore_week_turn(turn).await;
        restored.expect("The turn was not restored.");
    };
    restore(first).await;
    assert_eq!(take_turn(&world, build(28)).await, None);
    restore(build(28)).await;
    let again = take_turn(&world, build(28)).await;
    assert_eq!(again.as_deref(), Some(keys.as_slice()));
}

#[tokio::test]
async fn list_open_brands_weekly() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await;
    let id = first.tenant.id;
    let second = world.add_brand(id, 2).await;
    let second = second.expect("The brand was not created.");
    world.run(CONFIRM, id).await;
    let list = async || {
        let readers = world.accounts.list_weekly_readers().await;
        let readers = readers.expect("The readers were not read.");
        readers
            .into_iter()
            .flat_map(|reader| reader.workspace_ids)
            .collect::<Vec<_>>()
    };
    assert_eq!(list().await, [id, second]);
    let now = Utc::now();
    let waits = [BrandWait {
        id: second,
        waits_from: Some(now - Duration::hours(1)),
    }];
    let saved = world.accounts.save_brand_waits(&waits, now).await;
    saved.expect("The wait was not saved.");
    assert_eq!(list().await, [id]);
    let choice = (MailKind::Weekly, false);
    let saved = world.accounts.save_mail_choice(first.person.id, choice);
    saved.await.expect("The choice was not saved.");
    assert!(list().await.is_empty());
}

fn build_product(handle: &str, price: i64) -> ProductDraft {
    let draft = serde_json::json!({
        "source": "shopify", "source_url": format!("https://glow.com/products/{handle}"),
        "title": handle, "price": price, "currency": "USD", "shop_name": "glow.com",
    });
    serde_json::from_value(draft).expect("The product is not valid.")
}

async fn find_lower_price(shops: &SurrealShopRepository, shop: &Shop, since: DateTime<Utc>) {
    let filter = ShopProductFilter {
        list: ListFilter {
            source: None,
            search: None,
            page: 1,
            per_page: 10,
        },
        sort: ShopProductSort::Lower,
        since: Some(since),
        has_all_colors: false,
    };
    let page = shops.list_shop_products(shop, &filter).await;
    let page = page.expect("The products were not read.");
    let first = &page.items[0];
    let prices = (first.details.price, first.was_price);
    assert_eq!(prices, (Some(1200), Some(1400)));
    let mut others = page.items[1..].iter();
    assert!(others.all(|row| row.was_price.is_none()));
    assert_eq!(page.items.len(), 5);
}

async fn save_prices(shops: &SurrealShopRepository, shop: &Shop, prices: &[(&str, i64)]) {
    for (handle, price) in prices {
        let product = build_product(handle, *price);
        let saved = shops.save_shop_product(shop, &product).await;
        saved.expect("The product was not saved.");
    }
}

#[tokio::test]
async fn count_lower_prices() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let shops = SurrealShopRepository::new(world.store.clone());
    let shop: ShopDraft = serde_json::from_value(serde_json::json!({
        "source": "shopify", "domain": "glow.com", "name": "Old Pine", "currency": "USD",
    }))
    .expect("The shop is not valid.");
    let shop = shops.save_shop(Uuid::new_v4(), &shop).await;
    let shop = shop.expect("The shop was not saved.");
    let old = [("lower", 1400), ("same", 1400), ("higher", 1400)];
    save_prices(&shops, &shop, &old).await;
    let new = [("lower", 1200), ("lower", 1200), ("same", 1400)];
    save_prices(&shops, &shop, &new).await;
    let others = [("higher", 1500), ("back", 1400), ("back", 1300)];
    save_prices(&shops, &shop, &others).await;
    save_prices(&shops, &shop, &[("back", 1400), ("new", 900)]).await;
    let ids = [shop.id, Uuid::new_v4()];
    let drops = shops.list_price_drops(&ids, Utc::now()).await;
    let drops = drops.expect("The prices were not read.");
    assert_eq!(drops.len(), 1);
    let first = (drops[0].shop_name.as_str(), drops[0].count);
    assert_eq!(first, ("Old Pine", 1));
    find_lower_price(&shops, &shop, drops[0].since).await;
    world.run(OLD_DROPS, shop.id).await;
    let drops = shops.list_price_drops(&[shop.id], Utc::now()).await;
    assert_eq!(drops.expect("The prices were not read.")[0].count, 0);
}
