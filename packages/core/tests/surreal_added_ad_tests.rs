mod board_shelf;

use board_shelf::{connect_store, create_test_folder, delete_test_bookmark, save_test_bookmark};
use chrono::Utc;
use kilat_core::adapter::surreal::{SurrealFolderRepository, SurrealMarketingRepository};
use kilat_core::domain::added_ad::{AddedAd, AddedAdRepository, AddedMark};
use kilat_core::domain::bookmark::BookmarkCopy;
use kilat_core::domain::folder_port::{BookmarkRepository, FolderRepository};
use kilat_core::domain::marketing_port::MarketingRepository;
use uuid::Uuid;

async fn save_test_ad(folders: &SurrealFolderRepository, owner: Uuid) -> AddedAd {
    let ad = AddedAd::build_picture(owner, "images/abc", Utc::now());
    let ad = ad.build_with_words(("Ember & Oak", "We roast each morning"), Utc::now());
    let saved = folders.save_added(&ad).await;
    saved.expect("Could not save the added ad.");
    ad
}

async fn list_test_marks(folders: &SurrealFolderRepository) -> Vec<AddedMark> {
    let marks = folders.list_marks().await;
    marks.expect("Could not list the added ads.")
}

#[tokio::test]
async fn hide_ad_from_others() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store.clone());
    let catalog = SurrealMarketingRepository::new(store);
    let owner = Uuid::new_v4();
    let ad = save_test_ad(&folders, owner).await;
    save_test_ad(&folders, owner).await;
    assert_eq!(list_test_marks(&folders).await.len(), 1);
    let own = folders.find_added(owner, ad.id).await;
    let own = own.expect("Could not find the added ad.");
    let own = own.expect("The added ad is not there.");
    assert_eq!(own.details.title, "We roast each morning");
    assert_eq!(own.image_key, ad.image_key);
    let other = folders.find_added(Uuid::new_v4(), ad.id).await;
    assert!(other.is_ok_and(|found| found.is_none()));
    let shared = catalog.find_ad(owner, ad.id).await;
    assert!(shared.is_ok_and(|found| found.is_none()));
}

#[tokio::test]
async fn list_removed_places() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let owner = Uuid::new_v4();
    let ad = save_test_ad(&folders, owner).await;
    assert!(list_test_marks(&folders).await[0].places.is_empty());
    let copy = BookmarkCopy::build_ad(ad.clone().build_ad(Utc::now()));
    assert_eq!(copy.details.link, None);
    let first = create_test_folder(&folders, owner).await;
    let second = create_test_folder(&folders, owner).await;
    let saved = save_test_bookmark(&folders, &first, &copy).await;
    save_test_bookmark(&folders, &second, &copy).await;
    delete_test_bookmark(&folders, &first, saved.id).await;
    let marks = list_test_marks(&folders).await;
    let removed = marks[0]
        .places
        .iter()
        .filter(|row| row.removed_at.is_some());
    assert_eq!((marks[0].places.len(), removed.count()), (2, 1));
    let deleted = folders.delete_folder(&second).await;
    deleted.expect("Could not delete the folder.");
    let marks = list_test_marks(&folders).await;
    assert!(marks[0].places.iter().all(|row| row.removed_at.is_some()));
    let deleted = folders.delete_added(ad.id).await;
    deleted.expect("Could not delete the added ad.");
    assert!(list_test_marks(&folders).await.is_empty());
    let restored = folders.restore_bookmark(&first, saved.id).await;
    assert!(restored.is_ok_and(|found| found.is_none()));
}
