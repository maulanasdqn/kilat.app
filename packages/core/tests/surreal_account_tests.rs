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

async fn assert_no_session(accounts: &SurrealAccountRepository, token_hash: &str) {
    let found = accounts
        .find_session(token_hash)
        .await
        .expect("Could not find the test rows.");
    assert!(found.is_none());
}

async fn save_reset_link(accounts: &SurrealAccountRepository, person: &Person) {
    let link = EmailLinkDraft {
        person_id: person.id,
        kind: EmailLinkKind::Reset,
        token_hash: "link".to_string(),
        expires_at: Utc::now() + Duration::hours(1),
    };
    accounts
        .save_email_link(&link)
        .await
        .expect("Could not save the test rows.");
}

async fn assert_link_taken_once(accounts: &SurrealAccountRepository, person: &Person) {
    let wrong_kind = accounts
        .take_email_link(EmailLinkKind::Confirm, "link")
        .await;
    assert_eq!(wrong_kind.expect("Could not take the test link."), None);
    let taken = accounts.take_email_link(EmailLinkKind::Reset, "link").await;
    assert_eq!(
        taken.expect("Could not take the test link."),
        Some(person.id)
    );
    let again = accounts.take_email_link(EmailLinkKind::Reset, "link").await;
    assert_eq!(again.expect("Could not take the test link."), None);
}

#[tokio::test]
async fn save_accounts_and_sessions() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = accounts
        .create_account(&build_draft("sam@example.com"))
        .await
        .expect("Could not create the test rows.");
    assert!(!person.is_confirmed());
    let again = accounts
        .create_account(&build_draft("sam@example.com"))
        .await;
    assert!(matches!(again, Err(DomainError::AlreadyExists(_))));
    accounts
        .save_session(&build_session(&person, "open", 1))
        .await
        .expect("Could not save the test rows.");
    let signed_in = accounts
        .find_session("open")
        .await
        .expect("Could not find the test rows.")
        .expect("The session is missing.");
    assert_eq!(signed_in.person.id, person.id);
    assert_eq!(signed_in.tenant.email, "sam@example.com");
    assert!(signed_in.tenant.active);
    accounts
        .save_session(&build_session(&person, "old", -1))
        .await
        .expect("Could not save the test rows.");
    assert_no_session(&accounts, "old").await;
    accounts
        .delete_session("open")
        .await
        .expect("Could not delete the test rows.");
    assert_no_session(&accounts, "open").await;
}

#[tokio::test]
async fn save_password_take_link() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let person = accounts
        .create_account(&build_draft("sam@example.com"))
        .await
        .expect("Could not create the test rows.");
    save_reset_link(&accounts, &person).await;
    assert_link_taken_once(&accounts, &person).await;
    accounts
        .save_session(&build_session(&person, "open", 1))
        .await
        .expect("Could not save the test rows.");
    accounts
        .save_password(person.id, "new")
        .await
        .expect("Could not save the test rows.");
    accounts
        .save_confirmation(person.id)
        .await
        .expect("Could not save the test rows.");
    assert_no_session(&accounts, "open").await;
    let found = accounts
        .find_person("sam@example.com")
        .await
        .expect("Could not find the test rows.")
        .expect("The person is missing.");
    assert_eq!(found.password_hash, "new");
    assert!(found.is_confirmed());
    assert!(accounts.save_password(Uuid::new_v4(), "new").await.is_err());
}

#[tokio::test]
async fn save_different_email() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let mut people = Vec::new();
    for email in ["wrong@example.com", "kim@example.com"] {
        let created = accounts.create_account(&build_draft(email)).await;
        people.push(created.expect("Could not create the test rows."));
    }
    let id = people[0].id;
    let link = EmailLinkDraft {
        person_id: id,
        kind: EmailLinkKind::Confirm,
        token_hash: "old".to_string(),
        expires_at: Utc::now() + Duration::hours(1),
    };
    let saved = accounts.save_email_link(&link).await;
    saved.expect("Could not save the test rows.");
    let used = accounts.save_email(id, "kim@example.com").await;
    assert!(matches!(used, Err(DomainError::AlreadyExists(_))));
    let person = accounts.save_email(id, "sam@example.com").await;
    let person = person.expect("Could not save the email.");
    assert_eq!(person.email, "sam@example.com");
    let taken = accounts.take_email_link(EmailLinkKind::Confirm, "old");
    assert_eq!(taken.await.expect("Could not read the link."), None);
    let draft = build_draft("wrong@example.com");
    let again = accounts.create_account(&draft);
    assert!(again.await.is_ok());
    let confirmed = accounts.save_confirmation(id).await;
    confirmed.expect("Could not confirm the email.");
    let late = accounts.save_email(id, "late@example.com").await;
    let late = late.expect("Could not read the person.");
    assert_eq!(late.email, "sam@example.com");
}
