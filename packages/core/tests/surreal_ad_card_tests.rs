mod ad_shelf;

use ad_shelf::{build_ad, build_day, build_running, connect_named_shelf, connect_shelf};
use futures_util::future::join_all;
use kilat_core::adapter::surreal::save_stale_cards;
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdvertiserFilter};
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use uuid::Uuid;

#[tokio::test]
async fn update_card_after_edit() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let draft = build_ad("mill", 1, "Fresh beans");
    shelf.save(&draft).await;
    shelf.save(&build_ad("mill", 2, "fresh  BEANS")).await;
    let edited = AdDraft {
        body: Some("Old beans".into()),
        ..draft.clone()
    };
    shelf.save(&edited).await;
    let page = shelf.list(build_running()).await;
    let counts: Vec<i64> = page.items.iter().map(|ad| ad.version_count).collect();
    assert_eq!((page.total, counts), (2, vec![1, 1]));
    shelf.save(&draft).await;
    let page = shelf.list(build_running()).await;
    assert_eq!((page.total, page.items[0].version_count), (1, 2));
    let stale = save_stale_cards(&shelf.store).await;
    assert_eq!(stale.expect("The cards did not save."), 0);
}

#[tokio::test]
async fn filter_video_by_country() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let picture = AdDraft {
        countries: vec!["US".into()],
        ..build_ad("mill", 1, "Fresh beans")
    };
    let video = AdDraft {
        countries: vec!["DE".into()],
        video_url: Some("https://img.example/mill.mp4".into()),
        ..build_ad("mill", 2, "Fresh beans")
    };
    let first = shelf.save(&picture).await;
    let second = shelf.save(&video).await;
    let build_video = |country: &str| AdFilter {
        media: AdMedia::Video,
        countries: vec![country.to_string()],
        ..build_running()
    };
    assert_eq!(shelf.list(build_video("US")).await.total, 0);
    let page = shelf.list(build_video("DE")).await;
    assert_eq!((page.total, page.items[0].id), (1, second.id));
    let pictures = AdFilter {
        media: AdMedia::Image,
        ..build_running()
    };
    let page = shelf.list(pictures).await;
    assert_eq!((page.total, page.items[0].id), (1, first.id));
}

#[tokio::test]
async fn save_versions_at_once() {
    let database = format!("run_{}", Uuid::new_v4().simple());
    let tenant_id = Uuid::new_v4();
    let mut shelves = Vec::new();
    for _ in 0..8 {
        let Some(shelf) = connect_named_shelf(database.clone(), tenant_id).await else {
            return;
        };
        shelves.push(shelf);
    }
    let saves = shelves.iter().enumerate().map(|(place, shelf)| async move {
        for step in 0..10 {
            let draft = build_ad("mill", place * 10 + step, "Fresh beans");
            shelf.save(&draft).await;
        }
    });
    join_all(saves).await;
    let page = shelves[0].list(build_running()).await;
    assert_eq!((page.total, page.items[0].version_count), (1, 80));
}

#[tokio::test]
async fn restore_missing_cards() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    shelf.save(&build_ad("mill", 1, "Fresh beans")).await;
    shelf.save(&build_ad("harbor", 2, "Old beans")).await;
    shelf
        .update("UPDATE ads SET created_at = time::now() - 5d")
        .await;
    assert_eq!(shelf.list(build_running()).await.total, 2);
    let lost = "DELETE ad_cards WHERE brand = 'mill'";
    let removed = shelf.store.run(lost, serde_json::Value::Null).await;
    removed.expect("The card did not go away.");
    assert_eq!(shelf.list(build_running()).await.total, 1);
    let restored = save_stale_cards(&shelf.store).await;
    assert_eq!(restored.expect("The cards did not save."), 1);
    assert_eq!(shelf.list(build_running()).await.total, 2);
}

#[tokio::test]
async fn save_later_start_day() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let draft = AdDraft {
        started_at: Some(build_day(-2)),
        ..build_ad("mill", 1, "Fresh beans")
    };
    shelf.save(&draft).await;
    let filter = AdvertiserFilter::build_default(build_running().list);
    let page = shelf.ads.list_advertisers(shelf.tenant_id, &filter).await;
    let page = page.expect("The brands did not load. Read the SurrealDB error.");
    assert_eq!(page.items[0].longest_days, Some(0));
}
