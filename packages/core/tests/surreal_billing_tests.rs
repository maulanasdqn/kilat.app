use chrono::{DateTime, Duration, SubsecRound, Utc};
use kilat_core::adapter::surreal::{
    SurrealBillingRepository, SurrealConfig, SurrealCreditRepository, SurrealStore,
};
use kilat_core::domain::billing::{BillingRepository, BillingStatus, Subscription};
use kilat_core::domain::credit::{CreditPeriod, CreditRepository, CreditRules, PlanKind, WorkKind};
use kilat_core::domain::plan_end::{EndReason, PlanEnd};
use uuid::Uuid;

const RULES: CreditRules = CreditRules {
    post: 74,
    video: 297,
    carousel: 74,
    article: 148,
    email: 12,
    look: 12,
    trial_days: 14,
    trial_credits: 230,
};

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

fn build_subscription(now: DateTime<Utc>) -> Subscription {
    Subscription {
        created_at: now,
        customer_id: "cus_1".to_string(),
        subscription_id: "sub_1".to_string(),
        item_id: "si_1".to_string(),
        plan: PlanKind::Starter,
        status: BillingStatus::Active,
        starts_at: now,
        ends_at: now + Duration::days(30),
        is_ending: false,
        trial_ends_at: Some(now),
        workspace_id: None,
        card_end: None,
    }
}

fn build_old_month(now: DateTime<Utc>) -> CreditPeriod {
    CreditPeriod {
        id: Uuid::new_v4(),
        plan: PlanKind::Starter,
        granted: 2_000,
        used_before: 0,
        ends_at: now - Duration::days(1),
        starts_at: now - Duration::days(31),
        open_until: None,
    }
}

#[tokio::test]
async fn save_newest_subscription() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealBillingRepository::new(store);
    let (workspace_id, now) = (Uuid::new_v4(), Utc::now().trunc_subsecs(0));
    let load = || async { repo.find_subscription(workspace_id).await };
    let empty = load().await.expect("The table did not answer.");
    assert_eq!(empty, None);
    let mut first = build_subscription(now);
    first.workspace_id = Some(workspace_id);
    let saved = repo.save_subscription(workspace_id, (&first, now)).await;
    saved.expect("The subscription was not saved.");
    let is_ending = true;
    let second = Subscription {
        is_ending,
        ..first.clone()
    };
    for (row, later) in [(&second, 5), (&first, 2)] {
        let moment = now + Duration::seconds(later);
        let saved = repo.save_subscription(workspace_id, (row, moment)).await;
        saved.expect("The subscription was not saved.");
    }
    let found = load().await.expect("The table did not answer.");
    assert_eq!(found, Some(second));
    let late = repo.list_late().await.expect("The table did not answer.");
    assert_eq!(late, []);
    let status = BillingStatus::PastDue;
    let refused = Subscription { status, ..first };
    let moment = now + Duration::seconds(9);
    let saved = repo
        .save_subscription(workspace_id, (&refused, moment))
        .await;
    saved.expect("The subscription was not saved.");
    let late = repo.list_late().await.expect("The table did not answer.");
    assert_eq!(late, [refused]);
    let owner = repo.find_workspace("sub_1").await;
    let owner = owner.expect("The table did not answer.");
    assert_eq!(owner, Some(workspace_id));
}

#[tokio::test]
async fn save_first_customer() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealBillingRepository::new(store);
    let workspace_id = Uuid::new_v4();
    let empty = repo.find_customer(workspace_id).await;
    assert_eq!(empty.expect("The table did not answer."), None);
    for id in ["cus_1", "cus_2"] {
        let saved = repo.save_customer(workspace_id, id).await;
        saved.expect("The customer was not saved.");
    }
    let found = repo.find_customer(workspace_id).await;
    let found = found.expect("The table did not answer.");
    assert_eq!(found.as_deref(), Some("cus_1"));
}

#[tokio::test]
async fn start_paid_period_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealCreditRepository::new(store);
    let (workspace_id, now) = (Uuid::new_v4(), Utc::now().trunc_subsecs(0));
    let trial = RULES.build_trial(now + Duration::seconds(1));
    let started = repo.load_period(workspace_id, &trial).await;
    started.expect("The trial did not start.");
    let paid = build_old_month(now);
    let start = |period: CreditPeriod| {
        let repo = &repo;
        async move { repo.start_next_period(workspace_id, &period).await }
    };
    let is_new = start(paid.clone()).await;
    assert!(is_new.expect("The month did not start."));
    let same = CreditPeriod {
        id: Uuid::new_v4(),
        ..paid.clone()
    };
    assert!(!start(same).await.expect("The month did not start."));
    let wanted = paid.build_use((WorkKind::Post, 74), now + Duration::minutes(3));
    let late = repo.try_take_credits(workspace_id, &wanted).await;
    assert!(!late.expect("The database refused the credits."));
    let last = now + Duration::days(2);
    let saved = repo.save_last_moment(paid.id, last).await;
    saved.expect("The last moment was not saved.");
    let open = repo.try_take_credits(workspace_id, &wanted).await;
    assert!(open.expect("The database refused the credits."));
    let found = repo.find_period(workspace_id).await;
    let found = found
        .expect("The table did not answer.")
        .expect("The workspace has no credit period.");
    assert_eq!((found.id, found.open_until), (paid.id, Some(last)));
}

#[tokio::test]
async fn save_plan_end_reason() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealBillingRepository::new(store);
    let end = PlanEnd {
        workspace_id: Uuid::new_v4(),
        plan: PlanKind::Pro,
        reason: EndReason::LittleUse,
        chosen_at: Utc::now().trunc_subsecs(0),
    };
    let saved = repo.save_plan_end(&end).await;
    saved.expect("The reason was not saved.");
    let found = repo.list_plan_ends(end.workspace_id).await;
    assert_eq!(found.expect("The table did not answer."), vec![end]);
    let other = repo.list_plan_ends(Uuid::new_v4()).await;
    assert!(other.expect("The table did not answer.").is_empty());
}
