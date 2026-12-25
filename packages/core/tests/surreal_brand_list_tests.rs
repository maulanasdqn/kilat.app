use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealAccountRepository, SurrealConfig, SurrealCreditRepository, SurrealStore,
};
use kilat_core::domain::account::{AccountDraft, MemberRole, SessionDraft, SignedIn};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::credit::{CreditRepository, CreditRules, WorkKind};
use kilat_core::domain::own_brand::{BrandOwner, OwnBrandRepository};
use serde_json::json;
use uuid::Uuid;

const RULES: CreditRules = CreditRules {
    post: 74,
    video: 297,
    trial_days: 14,
    trial_credits: 100,
};

struct BrandWorld {
    store: SurrealStore,
    accounts: SurrealAccountRepository,
    person_id: Uuid,
}

impl BrandWorld {
    async fn build() -> Option<Self> {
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

    async fn open_session(&self, token: &str) -> SignedIn {
        let draft = SessionDraft {
            person_id: self.person_id,
            token_hash: token.to_string(),
            expires_at: Utc::now() + Duration::days(1),
        };
        let saved = self.accounts.save_session(&draft).await;
        saved.expect("The session was not saved.");
        self.load_session(token).await.expect("No session opened.")
    }

    async fn load_session(&self, token: &str) -> Option<SignedIn> {
        let found = self.accounts.find_session(token).await;
        found.expect("The session was not read.")
    }

    async fn add_brand(&self, workspace_id: Uuid, max: i64) -> Option<Uuid> {
        let owner = BrandOwner {
            person_id: self.person_id,
            workspace_id,
        };
        let created = self.accounts.create_own_brand(owner, max).await;
        created.expect("The brand was not created.")
    }

    async fn run(&self, query: &str, id: Uuid) {
        let done = self.store.run(query, json!({ "id": id })).await;
        done.expect("The query did not run.");
    }
}

#[tokio::test]
async fn create_brands_to_limit() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    assert_eq!(world.add_brand(first, 1).await, None);
    let second = world
        .add_brand(first, 3)
        .await
        .expect("The brand was not created.");
    let third = world
        .add_brand(second, 3)
        .await
        .expect("The brand was not created.");
    assert_eq!(world.add_brand(second, 3).await, None);
    let own = world.accounts.list_own_brands(world.person_id).await;
    let own = own.expect("The brands were not read.");
    assert_eq!(own, [first, second, third]);
    for id in own {
        let account = world.accounts.list_account_brands(id).await;
        let account = account.expect("The account was not read.");
        assert_eq!(account.len(), 3);
        assert!(account.contains(&second));
    }
    let alone = Uuid::new_v4();
    let account = world.accounts.list_account_brands(alone).await;
    assert_eq!(account.expect("The account was not read."), [alone]);
    let stranger = BrandOwner {
        person_id: Uuid::new_v4(),
        workspace_id: first,
    };
    let created = world.accounts.create_own_brand(stranger, 9).await;
    assert_eq!(created.expect("The query did not run."), None);
}

#[tokio::test]
async fn open_last_brand_again() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    let second = world
        .add_brand(first, 2)
        .await
        .expect("The brand was not created.");
    let accounts = &world.accounts;
    let open = |id| async move {
        let opened = accounts.open_own_brand("one", id).await;
        opened.expect("The brand did not open.")
    };
    assert!(!open(Uuid::new_v4()).await);
    assert!(open(second).await);
    let signed_in = world
        .load_session("one")
        .await
        .expect("The session was not found.");
    assert_eq!(signed_in.tenant.id, second);
    assert_eq!(signed_in.role, MemberRole::Owner);
    assert_eq!(world.open_session("two").await.tenant.id, second);
    let query = "DELETE memberships WHERE tenant_id = <string>$id";
    world.run(query, second).await;
    assert!(world.load_session("one").await.is_none());
    assert_eq!(world.open_session("three").await.tenant.id, first);
}

#[tokio::test]
async fn use_credits_together() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    let second = world
        .add_brand(first, 2)
        .await
        .expect("The brand was not created.");
    let credits = SurrealCreditRepository::new(world.store.clone());
    let trial = RULES.build_trial(Utc::now());
    let period = credits.load_period(second, &trial).await;
    let period = period.expect("No period started.");
    let other = RULES.build_trial(Utc::now());
    let same = credits.load_period(first, &other).await;
    assert_eq!(same.expect("The period was not read.").id, period.id);
    let hold = Utc::now() + Duration::hours(1);
    let wanted = period.build_use((WorkKind::Post, 74), hold);
    let taken = credits.try_take_credits(second, &wanted).await;
    assert!(taken.expect("The credits were not read."));
    let wanted = period.build_use((WorkKind::Post, 74), hold);
    let taken = credits.try_take_credits(first, &wanted).await;
    assert!(!taken.expect("The credits were not read."));
}

#[tokio::test]
async fn find_brand_of_post() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let first = world.open_session("one").await.tenant.id;
    let post_id = Uuid::new_v4();
    let query = format!(
        "CREATE type::record('posts', <uuid>'{post_id}') SET workspace_id = <string>$id RETURN NONE"
    );
    world.run(&query, first).await;
    let find = |person_id| world.accounts.find_post_brand(person_id, post_id);
    let own = find(world.person_id).await.expect("The post was not read.");
    assert_eq!(own, Some(first));
    let other = find(Uuid::new_v4()).await;
    assert_eq!(other.expect("The post was not read."), None);
}
