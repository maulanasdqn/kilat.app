mod ad_shelf;

use ad_shelf::{build_ad, build_day, build_running, connect_shelf, AdShelf, LIST};
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdvertiserFilter, AdvertiserSort};
use kilat_core::domain::brand_follow::BrandScope;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;

async fn save_nine_versions(shelf: &AdShelf) {
    for handle in 0..9 {
        let age = 86 + i64::try_from(handle).unwrap_or(0);
        let draft = AdDraft {
            started_at: Some(build_day(age)),
            ..build_ad("harbor", handle, "Your coffee is  six months old")
        };
        shelf.save(&draft).await;
    }
}

#[tokio::test]
async fn shows_one_card_for_nine_versions() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_nine_versions(&shelf).await;
    shelf.save(&build_ad("harbor", 20, "A new roast")).await;
    let past = "UPDATE ads SET last_seen_at = time::now() - 3d WHERE source_url = \
        'https://ads.example/harbor/0'";
    shelf.change(past).await;
    let page = shelf.list(build_running()).await;
    assert_eq!(page.total, 2);
    let first = &page.items[0];
    assert_eq!((first.version_count, first.live_count), (9, 8));
    assert_eq!(first.days_running, Some(94));
    assert_eq!(first.details.source_url, "https://ads.example/harbor/8");
    let versions = shelf.ads.list_versions(shelf.tenant_id, first.id).await;
    let versions = versions.expect("The versions did not load. Read the SurrealDB error.");
    assert_eq!(versions.len(), 9);
    let found = shelf.ads.find_ad(shelf.tenant_id, versions[8].id).await;
    let found = found.expect("The ad did not load. Read the SurrealDB error.");
    let found = found.expect("The ad is missing. Save it before the read.");
    assert_eq!((found.version_count, found.days_running), (9, Some(94)));
}

#[tokio::test]
async fn counts_a_brand_by_its_cards() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_nine_versions(&shelf).await;
    shelf.save(&build_ad("harbor", 20, "A new roast")).await;
    let filter = AdvertiserFilter {
        list: LIST,
        sort: AdvertiserSort::Ads,
        countries: Vec::new(),
        scope: BrandScope::default(),
    };
    let brands = shelf.ads.list_advertisers(shelf.tenant_id, &filter).await;
    let brands = brands.expect("The brands did not load. Read the SurrealDB error.");
    let page = shelf
        .list(AdFilter {
            brand: Some("harbor".into()),
            ..build_running()
        })
        .await;
    assert_eq!((brands.items[0].ad_count, page.total), (2, 2));
    assert_eq!(brands.items[0].longest_days, Some(94));
}

#[tokio::test]
async fn compares_the_picture_when_there_is_no_text() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let first = build_ad("mill", 1, "");
    let same = AdDraft {
        source_url: "https://ads.example/mill/again".into(),
        image_url: Some("https://img.example/1.jpg?sign=other".into()),
        ..first.clone()
    };
    for draft in [first, same, build_ad("mill", 2, "")] {
        shelf.save(&draft).await;
    }
    assert_eq!(shelf.list(build_running()).await.total, 2);
}

#[tokio::test]
async fn finds_the_version_that_fits_the_filter() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_nine_versions(&shelf).await;
    let video = AdDraft {
        video_url: Some("https://video.example/a.mp4".into()),
        ..build_ad("harbor", 30, "your coffee is six months OLD")
    };
    shelf.save(&video).await;
    let filter = AdFilter {
        media: AdMedia::Video,
        min_days: Some(90),
        ..build_running()
    };
    let page = shelf.list(filter).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].details.source_url, video.source_url);
    assert_eq!(page.items[0].version_count, 10);
}
