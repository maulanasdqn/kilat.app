use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::AccountDraft;
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::launch::{LaunchRepository, LaunchTurn, LaunchVisitor};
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

fn build_visitor(email: &str, key: Uuid, source: Option<&str>) -> LaunchVisitor {
    LaunchVisitor {
        email: email.to_string(),
        key,
        source: source.map(ToString::to_string),
        language: Some("de-de".to_string()),
        created_at: Utc::now(),
    }
}

fn build_turn(now: DateTime<Utc>) -> LaunchTurn {
    LaunchTurn {
        now,
        retry_before: now - Duration::hours(1),
        max_tries: 2,
        size: 10,
    }
}

async fn list_counts(accounts: &SurrealAccountRepository) -> Vec<(Option<String>, usize)> {
    let sources = accounts.list_launch_sources().await.unwrap();
    let rows = sources.into_iter().map(|row| (row.source, row.count));
    rows.collect()
}

#[tokio::test]
async fn save_and_count_visitors() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    let key = Uuid::new_v4();
    let visitors = [
        build_visitor("ana@exmaple.com", key, Some("google")),
        build_visitor("ana@example.com", key, Some("google")),
        build_visitor("ana@example.com", Uuid::new_v4(), Some("other")),
        build_visitor("bea@example.com", Uuid::new_v4(), Some("google")),
        build_visitor("cleo@example.com", Uuid::new_v4(), None),
    ];
    for visitor in &visitors {
        accounts.save_launch_visitor(visitor).await.unwrap();
    }
    let counts = list_counts(&accounts).await;
    assert_eq!(counts, [(Some("google".to_string()), 2), (None, 1)]);
}

#[tokio::test]
async fn take_each_email_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store);
    for email in ["ana@example.com", "bea@example.com", "sam@example.com"] {
        let visitor = build_visitor(email, Uuid::new_v4(), None);
        accounts.save_launch_visitor(&visitor).await.unwrap();
    }
    let draft = AccountDraft {
        email: "sam@example.com".to_string(),
        password_hash: "hash".to_string(),
    };
    accounts.create_account(&draft).await.unwrap();
    let now = Utc::now();
    let mut taken = Vec::new();
    for hours in [0, 0, 2, 4] {
        let turn = build_turn(now + Duration::hours(hours));
        taken.push(accounts.take_launch_emails(turn).await.unwrap());
        accounts
            .delete_launch_visitor("ana@example.com")
            .await
            .unwrap();
    }
    let (first, second) = (["ana@example.com", "bea@example.com"], ["bea@example.com"]);
    assert_eq!(taken[0], first);
    assert!(taken[1].is_empty());
    assert_eq!(taken[2], second);
    assert!(taken[3].is_empty());
    assert!(list_counts(&accounts).await.is_empty());
}
