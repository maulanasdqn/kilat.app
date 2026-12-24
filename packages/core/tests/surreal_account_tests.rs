use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::{
    AccountDraft, EmailLinkDraft, EmailLinkKind, Person, SessionDraft,
};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::error::DomainError;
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

fn build_draft(email: &str) -> AccountDraft {
    AccountDraft {
        email: email.to_string(),
        password_hash: "hash".to_string(),
    }
}

fn build_session(person: &Person, token_hash: &str, hours: i64) -> SessionDraft {
    SessionDraft {
        person_id: person.id,
        token_hash: token_hash.to_string(),
        expires_at: Utc::now() + Duration::hours(hours),
    }
}

#[tokio::test]
async fn saves_accounts_and_sessions() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = accounts
        .create_account(&build_draft("sam@example.com"))
        .await
        .expect("Create failed.");
    assert!(!person.is_confirmed());
    let again = accounts
        .create_account(&build_draft("sam@example.com"))
        .await;
    assert!(matches!(again, Err(DomainError::AlreadyExists(_))));
    accounts
        .save_session(&build_session(&person, "open", 1))
        .await
        .expect("Save failed.");
    let signed_in = accounts
        .find_session("open")
        .await
        .expect("Find failed.")
        .expect("The session is missing.");
    assert_eq!(signed_in.person.id, person.id);
    assert_eq!(signed_in.tenant.email, "sam@example.com");
    assert!(signed_in.tenant.active);
    accounts
        .save_session(&build_session(&person, "old", -1))
        .await
        .expect("Save failed.");
    assert!(accounts
        .find_session("old")
        .await
        .expect("Find failed.")
        .is_none());
    accounts
        .delete_session("open")
        .await
        .expect("Delete failed.");
    assert!(accounts
        .find_session("open")
        .await
        .expect("Find failed.")
        .is_none());
}

#[tokio::test]
async fn saves_passwords_and_takes_links() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = accounts
        .create_account(&build_draft("sam@example.com"))
        .await
        .expect("Create failed.");
    let link = EmailLinkDraft {
        person_id: person.id,
        kind: EmailLinkKind::Reset,
        token_hash: "link".to_string(),
        expires_at: Utc::now() + Duration::hours(1),
    };
    accounts.save_email_link(&link).await.expect("Save failed.");
    let wrong_kind = accounts
        .take_email_link(EmailLinkKind::Confirm, "link")
        .await;
    assert_eq!(wrong_kind.expect("Take failed."), None);
    let taken = accounts.take_email_link(EmailLinkKind::Reset, "link").await;
    assert_eq!(taken.expect("Take failed."), Some(person.id));
    let again = accounts.take_email_link(EmailLinkKind::Reset, "link").await;
    assert_eq!(again.expect("Take failed."), None);
    accounts
        .save_session(&build_session(&person, "open", 1))
        .await
        .expect("Save failed.");
    accounts
        .save_password(person.id, "new")
        .await
        .expect("Save failed.");
    accounts
        .save_confirmation(person.id)
        .await
        .expect("Save failed.");
    assert!(accounts
        .find_session("open")
        .await
        .expect("Find failed.")
        .is_none());
    let found = accounts
        .find_person("sam@example.com")
        .await
        .expect("Find failed.")
        .expect("The person is missing.");
    assert_eq!(found.password_hash, "new");
    assert!(found.is_confirmed());
    assert!(accounts.save_password(Uuid::new_v4(), "new").await.is_err());
}
