use kilat_core::adapter::surreal::{SurrealConfig, SurrealMoveRepository, SurrealStore};
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

#[tokio::test]
async fn take_mail_one_time() {
    let Some(store) = connect_store().await else {
        return;
    };
    let moves = SurrealMoveRepository::new(store);
    let ids = (Uuid::new_v4(), Uuid::new_v4());
    for (kind, is_new) in [("before", true), ("before", false), ("moved", true)] {
        let taken = moves.try_take_mail(ids, kind).await;
        assert_eq!(taken.expect("The email did not save."), is_new);
    }
    let deleted = moves.delete_mail(ids, "before").await;
    deleted.expect("The email did not go away.");
    let taken = moves.try_take_mail(ids, "before").await;
    assert!(taken.expect("The email did not save."));
}
