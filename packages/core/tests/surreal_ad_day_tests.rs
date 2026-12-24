mod ad_shelf;

use ad_shelf::{build_ad, build_day, build_running, connect_shelf};
use kilat_core::adapter::surreal::save_stale_cards;
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::marketing::AdDraft;

#[tokio::test]
async fn read_first_day_fallback() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let draft = AdDraft {
        started_at: None,
        ..build_ad("mill", 1, "")
    };
    let saved = shelf.save(&draft).await;
    let long = || AdFilter {
        min_days: Some(30),
        ..build_running()
    };
    assert_eq!(shelf.list(long()).await.total, 0);
    let past = "UPDATE ads SET created_at = time::now() - 41d";
    shelf.update(past).await;
    let page = shelf.list(long()).await;
    assert_eq!((page.total, page.items[0].id), (1, saved.id));
    assert_eq!(page.items[0].days_running, None);
    assert_eq!(page.items[0].days_since_found, Some(41));
}

#[tokio::test]
async fn save_keeps_source_day() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let draft = AdDraft {
        started_at: Some(build_day(50)),
        last_shown_at: Some(build_day(8)),
        ..build_ad("mill", 1, "")
    };
    shelf.save(&draft).await;
    let page = shelf.list(build_running()).await;
    assert_eq!(page.items[0].days_running, Some(42));
    assert_eq!(page.items[0].days_since_seen, Some(8));
    assert_eq!(page.items[0].live_count, 0);
}

#[tokio::test]
async fn update_old_ad_keys() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let draft = AdDraft {
        source: "google_ads".into(),
        title: "mill ad".into(),
        ..build_ad("mill", 1, "")
    };
    shelf.save(&draft).await;
    let old = "UPDATE ads UNSET version_key";
    shelf.update(old).await;
    let saved = shelf.store.save_schema().await;
    saved.expect("The schema did not save. Read the SurrealDB error.");
    let cards = save_stale_cards(&shelf.store).await;
    assert_eq!(cards.expect("The cards did not save."), 0);
    let page = shelf.list(build_running()).await;
    assert_eq!(page.items[0].details.title, "mill on Google");
    assert_eq!(page.items[0].version_count, 1);
}

#[tokio::test]
async fn find_stopped_ads() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let build_old = |days: i64| AdDraft {
        started_at: Some(build_day(50)),
        last_shown_at: Some(build_day(days)),
        ..build_ad("mill", usize::try_from(days).unwrap_or(1), "")
    };
    let stopped = shelf.save(&build_old(8)).await;
    let live = shelf.save(&build_old(1)).await;
    let ads = shelf.find(&[stopped.id, live.id]).await;
    let is_stopped = |id| ads.iter().any(|ad| ad.id == id && ad.is_stopped);
    assert!(is_stopped(stopped.id));
    assert!(!is_stopped(live.id));
    assert_eq!(ads.len(), 2);
}

#[tokio::test]
async fn find_type_in_german() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let draft = AdDraft {
        title: "Frische Kaffeebohnen".into(),
        ..build_ad("mill", 1, "")
    };
    shelf.save(&draft).await;
    let find = |word: &str| {
        let mut filter = build_running();
        filter.list.search = Some(word.to_string());
        shelf.list(filter)
    };
    assert_eq!(find("coffee beans").await.total, 1);
    assert_eq!(find("coffee mug").await.total, 0);
}
