use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealAccountRepository, SurrealConfig, SurrealStore, SurrealTenantRepository,
};
use kilat_core::domain::account::{AccountDraft, Person};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::email_change::{EmailChangeRepository, NewEmailDraft};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::own_brand::{BrandOwner, OwnBrandRepository};
use kilat_core::domain::port::TenantRepository;
use uuid::Uuid;

const NEW_EMAIL: &str = "sam@new.example";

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

async fn create_person(accounts: &SurrealAccountRepository, email: &str) -> Person {
    let draft = AccountDraft {
        email: email.to_string(),
        password_hash: "hash".to_string(),
    };
    let created = accounts.create_account(&draft).await;
    created.expect("Could not create the test rows.")
}

async fn save_wish(accounts: &SurrealAccountRepository, wish: (&Person, &str, &str)) {
    let draft = NewEmailDraft {
        person_id: wish.0.id,
        email: wish.1.to_string(),
        token_hash: wish.2.to_string(),
        expires_at: Utc::now() + Duration::hours(1),
    };
    let saved = accounts.save_new_email(&draft).await;
    saved.expect("Could not save the test rows.");
}

async fn load_emails(store: &SurrealStore) -> Vec<String> {
    let tenants = SurrealTenantRepository::new(store.clone());
    let rows = tenants.list(10, 0).await;
    let rows = rows.expect("Could not read the test rows.");
    let mut emails: Vec<String> = rows.into_iter().map(|row| row.email).collect();
    emails.sort();
    emails
}

#[tokio::test]
async fn move_email_of_account() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store.clone());
    let sam = create_person(&accounts, "sam@example.com").await;
    let kim = create_person(&accounts, "kim@example.com").await;
    let listed = accounts.list_own_brands(sam.id).await;
    let first = listed.expect("Could not read the test rows.")[0];
    let owner = BrandOwner {
        person_id: sam.id,
        workspace_id: first,
    };
    let created = accounts.create_own_brand(owner, 4).await;
    let extra = created.expect("Could not create the test rows.");
    let extra = extra.expect("The second brand is missing.");
    save_wish(&accounts, (&sam, "typed@wrong.example", "old")).await;
    save_wish(&accounts, (&sam, NEW_EMAIL, "new")).await;
    for (person, token) in [(&sam, "old"), (&kim, "new")] {
        let used = accounts.use_new_email(person.id, token).await;
        assert_eq!(used.expect("Could not read the link."), None);
    }
    let used = accounts.use_new_email(sam.id, "new").await;
    let saved = used.expect("Could not use the link.");
    let saved = saved.expect("The link is missing.");
    assert_eq!(saved.old_email, "sam@example.com");
    assert_eq!(saved.account_id, Some(first));
    let wanted = [
        "kim@example.com".to_string(),
        NEW_EMAIL.to_string(),
        format!("{NEW_EMAIL} {extra}"),
    ];
    assert_eq!(load_emails(&store).await, wanted);
    let found = accounts.find_person(NEW_EMAIL).await;
    let person = found.expect("Could not read the person.");
    assert!(person.expect("The person is missing.").is_confirmed());
    create_person(&accounts, "sam@example.com").await;
}

#[tokio::test]
async fn reject_used_email() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let sam = create_person(&accounts, "sam@example.com").await;
    save_wish(&accounts, (&sam, NEW_EMAIL, "new")).await;
    create_person(&accounts, NEW_EMAIL).await;
    let used = accounts.use_new_email(sam.id, "new").await;
    assert!(matches!(used, Err(DomainError::AlreadyExists(_))));
    let found = accounts.find_person("sam@example.com").await;
    let person = found.expect("Could not read the person.");
    assert!(!person.expect("The person moved.").is_confirmed());
}
