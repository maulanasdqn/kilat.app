#![allow(dead_code)]

use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::{AccountDraft, SessionDraft, SignedIn};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::own_brand::{BrandOwner, OwnBrandRepository};
use serde_json::json;
use uuid::Uuid;

pub struct BrandWorld {
    pub store: SurrealStore,
    pub accounts: SurrealAccountRepository,
    pub person_id: Uuid,
}

impl BrandWorld {
    pub async fn build() -> Option<Self> {
        let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
        let config = SurrealConfig {
            url,
            namespace: "kilat_test".to_string(),
            database: format!("run_{}", Uuid::new_v4().simple()),
            username: "root".to_string(),
            password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
        };
        let store = SurrealStore::connect(&config).await;
        let store = store.expect("SurrealDB did not connect.");
        let accounts = SurrealAccountRepository::new(store.clone());
        let draft = AccountDraft {
            email: "sam@example.com".to_string(),
            password_hash: "hash".to_string(),
        };
        let person = accounts.create_account(&draft).await;
        let person_id = person.expect("The account was not created.").id;
        Some(Self {
            store,
            accounts,
            person_id,
        })
    }

    pub async fn open_session(&self, token: &str) -> SignedIn {
        let draft = SessionDraft {
            person_id: self.person_id,
            token_hash: token.to_string(),
            expires_at: Utc::now() + Duration::days(1),
        };
        let saved = self.accounts.save_session(&draft).await;
        saved.expect("The session was not saved.");
        self.load_session(token).await.expect("No session opened.")
    }

    pub async fn load_session(&self, token: &str) -> Option<SignedIn> {
        let found = self.accounts.find_session(token).await;
        found.expect("The session was not read.")
    }

    pub async fn add_brand(&self, workspace_id: Uuid, max: i64) -> Option<Uuid> {
        let owner = BrandOwner {
            person_id: self.person_id,
            workspace_id,
        };
        let created = self.accounts.create_own_brand(owner, max).await;
        created.expect("The brand was not created.")
    }

    pub async fn run(&self, query: &str, id: Uuid) {
        let done = self.store.run(query, json!({ "id": id })).await;
        done.expect("The query did not run.");
    }
}
