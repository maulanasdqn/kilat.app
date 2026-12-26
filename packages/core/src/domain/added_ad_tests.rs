use super::*;

fn build_link_ad(workspace_id: Uuid) -> AddedAd {
    let link = "https://www.facebook.com/ads/library/?id=1";
    AddedAd::build(
        workspace_id,
        AdDraft::build_empty("meta_ads", link),
        Utc::now(),
    )
}

fn build_mark(updated_hours: i64, places: &[Option<i64>]) -> AddedMark {
    let now = Utc::now();
    AddedMark {
        id: Uuid::new_v4(),
        image_key: None,
        updated_at: now - Duration::hours(updated_hours),
        places: places
            .iter()
            .map(|seconds| AddedPlace {
                removed_at: seconds.map(|seconds| now - Duration::seconds(seconds)),
            })
            .collect(),
    }
}

#[test]
fn use_link_as_id() {
    let owner = Uuid::new_v4();
    let first = build_link_ad(owner);
    assert_eq!(first.id, build_link_ad(owner).id);
    assert_ne!(first.id, build_link_ad(Uuid::new_v4()).id);
    let keys = [owner, Uuid::new_v4()].map(|id| build_added_key(id, b"picture"));
    assert_ne!(keys[0], keys[1]);
}

#[test]
fn build_title_from_words() {
    let ad = build_link_ad(Uuid::new_v4());
    let ad = ad.build_with_words((" ", "\n Fresh beans \nOnly today"), Utc::now());
    assert_eq!(ad.details.title, "Fresh beans");
    assert_eq!(ad.details.body.as_deref(), Some("Fresh beans \nOnly today"));
    assert_eq!(ad.details.brand, None);
}

#[test]
fn merge_old_words() {
    let owner = Uuid::new_v4();
    let words = ("Ember & Oak", "We roast each morning");
    let old = build_link_ad(owner).build_with_words(words, Utc::now());
    let old = AddedAd {
        image_key: Some("images/a".into()),
        ..old
    };
    let merged = build_link_ad(owner).merge_old(old.clone());
    assert_eq!(merged.details.title, "We roast each morning");
    assert_eq!(merged.image_key.as_deref(), Some("images/a"));
    assert_eq!(merged.created_at, old.created_at);
}

#[test]
fn count_days_of_ad() {
    let now = Utc::now();
    let details = AdDraft {
        started_at: Some(now - Duration::days(94)),
        ..AdDraft::build_empty("meta_ads", "link")
    };
    let ad = AddedAd::build(Uuid::new_v4(), details, now);
    assert_eq!(ad.build_ad(now).days_running, Some(94));
    let picture = AddedAd::build_picture(Uuid::new_v4(), "images/a", now);
    assert_eq!(picture.build_ad(now).days_running, None);
}

#[test]
fn find_lost_ads() {
    let now = Utc::now();
    let is_lost = |hours, places: &[Option<i64>]| build_mark(hours, places).is_lost(now);
    assert!(!is_lost(1, &[]));
    assert!(is_lost(25, &[]));
    assert!(!is_lost(25, &[None]));
    assert!(!is_lost(25, &[Some(10)]));
    assert!(is_lost(25, &[Some(70)]));
    assert!(!is_lost(25, &[Some(70), None]));
    assert!(!is_lost(0, &[Some(70)]));
}
