mod ad_shelf;

use ad_shelf::{build_ad, build_day, build_running, connect_shelf};
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::marketing::AdDraft;

#[tokio::test]
async fn uses_the_first_day_in_kilat_when_the_source_has_none() {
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
    shelf.change(past).await;
    let page = shelf.list(long()).await;
    assert_eq!((page.total, page.items[0].id), (1, saved.id));
    assert_eq!(page.items[0].days_running, None);
    assert_eq!(page.items[0].days_since_found, Some(41));
}

#[tokio::test]
async fn keeps_the_last_day_that_the_source_gives() {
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
async fn gives_old_ads_a_version_key_and_a_name() {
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
    shelf.change(old).await;
    let saved = shelf.store.save_schema().await;
    saved.expect("The schema did not save. Read the SurrealDB error.");
    let page = shelf.list(build_running()).await;
    assert_eq!(page.items[0].details.title, "mill on Google");
    assert_eq!(page.items[0].version_count, 1);
}
