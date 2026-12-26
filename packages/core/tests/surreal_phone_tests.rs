use chrono::{Duration, SubsecRound, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::SessionDraft;
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::phone::{Phone, PhoneRepository};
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

fn build_phone(name: &str) -> Phone {
    Phone {
        address: format!("https://web.push.apple.com/{name}"),
        public_key: "key".to_string(),
        secret: "secret".to_string(),
    }
}

async fn save_session(accounts: &SurrealAccountRepository, (person_id, name): (Uuid, &str)) {
    let draft = SessionDraft {
        person_id,
        token_hash: name.to_string(),
        expires_at: (Utc::now() + Duration::days(3)).trunc_subsecs(3),
    };
    let saved = accounts.save_session(&draft).await;
    saved.expect("The database saves a session.");
}

async fn save_phone(accounts: &SurrealAccountRepository, (session, name): (&str, &str)) {
    let saved = accounts.save_phone(session, &build_phone(name)).await;
    saved.expect("The database saves a phone.");
}

async fn list_phones(accounts: &SurrealAccountRepository, person_id: Uuid) -> Vec<Phone> {
    let found = accounts.list_phones(person_id).await;
    found.expect("The database lists the phones.")
}

#[tokio::test]
async fn save_phone_of_session() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let (person_id, other_id) = (Uuid::new_v4(), Uuid::new_v4());
    for login in [(person_id, "one"), (person_id, "two"), (other_id, "three")] {
        save_session(&accounts, login).await;
    }
    for row in [("one", "a"), ("one", "b"), ("two", "c"), ("missing", "d")] {
        save_phone(&accounts, row).await;
    }
    let own = list_phones(&accounts, person_id).await;
    assert_eq!(own, [build_phone("b"), build_phone("c")]);
    save_phone(&accounts, ("three", "b")).await;
    let own = list_phones(&accounts, person_id).await;
    assert_eq!(own, [build_phone("c")]);
    let others = list_phones(&accounts, other_id).await;
    assert_eq!(others, [build_phone("b")]);
    let found = accounts.find_phone("two").await;
    let found = found.expect("The database finds a phone.");
    assert_eq!(found, Some(build_phone("c")));
    let removed = accounts.delete_session("two").await;
    removed.expect("The database removes a session.");
    assert!(list_phones(&accounts, person_id).await.is_empty());
    let removed = accounts.delete_phone(&build_phone("b").address).await;
    removed.expect("The database removes a phone.");
    assert!(list_phones(&accounts, other_id).await.is_empty());
}

#[tokio::test]
async fn save_one_sender_key() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let (first, second) = tokio::join!(
        accounts.save_sender_key("first"),
        accounts.save_sender_key("second")
    );
    let first = first.expect("The key is saved.");
    assert_eq!(first, second.expect("The key is saved."));
    let third = accounts.save_sender_key("third").await;
    assert_eq!(third.expect("The key is saved."), first);
}
