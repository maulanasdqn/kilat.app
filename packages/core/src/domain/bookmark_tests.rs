use chrono::Duration;

use super::*;
use crate::domain::marketing::AdDraft;

fn build_bookmark(title: &str) -> BookmarkDraft {
    BookmarkDraft {
        kind: BookmarkKind::Shop,
        target_id: Uuid::new_v4(),
        title: title.into(),
        image_url: None,
        link: None,
    }
}

fn build_saved_ad(days_ago: i64) -> Ad {
    let details: AdDraft = serde_json::from_value(serde_json::json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": "Fresh beans",
    }))
    .expect("The test ad did not parse.");
    let day = Utc::now() - Duration::days(days_ago);
    let row = serde_json::json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": details.source,
        "source_url": details.source_url, "title": details.title, "last_seen_at": day,
        "days_running": 12, "days_since_seen": 0, "days_since_found": 5, "created_at": day,
    });
    serde_json::from_value(row).expect("The test ad row did not parse.")
}

fn build_saved_bookmark(ad: &Ad, days_ago: i64) -> Bookmark {
    Bookmark {
        id: Uuid::new_v4(),
        folder_id: Uuid::new_v4(),
        details: BookmarkCopy::build_ad(ad.clone()).details,
        image_key: None,
        ad: Some(ad.clone()),
        note: None,
        created_at: Utc::now() - Duration::days(days_ago),
    }
}

#[test]
fn validate_trims_bookmark_title() {
    let saved =
        validate_bookmark_draft(&build_bookmark(" Glossier ")).expect("Title was rejected.");
    assert_eq!(saved.title, "Glossier");
}

#[test]
fn validate_rejects_empty_title() {
    assert!(validate_bookmark_draft(&build_bookmark(" ")).is_err());
}

#[test]
fn validate_removes_empty_note() {
    let empty = NoteDraft { note: "  ".into() };
    assert_eq!(validate_note(&empty).expect("The note was rejected."), None);
    let long = NoteDraft {
        note: "x".repeat(501),
    };
    assert!(validate_note(&long).is_err());
}

#[test]
fn set_ad_without_row() {
    let ad = build_saved_ad(30);
    let mut bookmark = build_saved_bookmark(&ad, 30);
    bookmark.set_ad(None);
    let kept = bookmark.ad.expect("The copy of the ad is missing.");
    assert_eq!(kept.days_running, Some(12));
    assert_eq!(kept.days_since_seen, Some(30));
    assert_eq!(kept.days_since_found, Some(35));
}

#[test]
fn set_ad_from_row() {
    let ad = build_saved_ad(30);
    let mut bookmark = build_saved_bookmark(&ad, 30);
    let fresh = Ad {
        days_running: Some(42),
        ..ad
    };
    bookmark.set_ad(Some(fresh));
    let days = bookmark.ad.and_then(|found| found.days_running);
    assert_eq!(days, Some(42));
}
