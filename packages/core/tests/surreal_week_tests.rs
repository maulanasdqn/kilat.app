mod brand_world;

use brand_world::BrandWorld;
use chrono::{Duration, NaiveDate, Utc};
use kilat_core::adapter::surreal::SurrealShopRepository;
use kilat_core::domain::brand_wait::{BrandWait, BrandWaitRepository};
use kilat_core::domain::mail_choice::{MailChoiceRepository, MailKind, WeekTurn};
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::shop::ShopDraft;
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

const CONFIRM: &str = "UPDATE people SET confirmed_at = time::now() WHERE $id";
const OLD_PRICES: &str = "UPDATE product_snapshots SET captured_at = time::now() - 8d WHERE $id";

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
    let save = async |handle: &str, price: i64| {
        let product = build_product(handle, price);
        let saved = shops.save_shop_product(&shop, &product).await;
        saved.expect("The product was not saved.");
    };
    for handle in ["lower", "same", "higher"] {
        save(handle, 1400).await;
    }
    world.run(OLD_PRICES, shop.id).await;
    save("lower", 1200).await;
    save("same", 1400).await;
    save("higher", 1500).await;
    save("new", 900).await;
    let drops = shops.list_price_drops(&[shop.id, Uuid::new_v4()]).await;
    let drops = drops.expect("The prices were not read.");
    let rows: Vec<(&str, usize)> = drops
        .iter()
        .map(|drop| (drop.shop_name.as_str(), drop.count))
        .collect();
    assert_eq!(rows, [("Old Pine", 1)]);
}
