use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::{AccountDraft, SessionDraft};
use kilat_core::domain::account_port::AccountRepository;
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
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

#[tokio::test]
async fn start_session_days_again() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let draft = AccountDraft {
        email: "sam@example.com".to_string(),
        password_hash: "hash".to_string(),
    };
    let created = accounts.create_account(&draft).await;
    let person = created.expect("Could not create the test rows.");
    for (token, hours) in [("late", 24), ("new", 29 * 24 + 1), ("old", -1)] {
        let session = SessionDraft {
            person_id: person.id,
            token_hash: token.to_string(),
            expires_at: Utc::now() + Duration::hours(hours),
        };
        let saved = accounts.save_session(&session).await;
        saved.expect("Could not save the test rows.");
    }
    let latest = Utc::now() + Duration::days(30);
    let update = |token| {
        let accounts = &accounts;
        async move {
            let changed = accounts.update_session(token, latest).await;
            changed.expect("The session did not change.")
        }
    };
    assert!(update("late").await);
    assert!(!update("late").await);
    assert!(!update("new").await);
    assert!(!update("old").await);
}
