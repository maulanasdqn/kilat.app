use super::*;

#[tokio::test]
async fn measure_saved_file() {
    let root = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let store = DiskMediaStore::new(root.clone());
    let photo = MediaObject {
        bytes: b"photo of a cup".to_vec(),
        content_type: "image/jpeg".to_string(),
    };
    store
        .save_object("images/cup", &photo)
        .await
        .expect("The photo did not save.");
    let size = store.find_size("images/cup").await;
    assert_eq!(size.expect("The size did not load."), Some(14));
    let missing = store.find_size("images/house").await;
    assert_eq!(missing.expect("The size did not load."), None);
    std::fs::remove_dir_all(root).expect("The folder did not go away.");
}
