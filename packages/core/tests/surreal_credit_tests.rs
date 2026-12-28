use std::sync::Arc;

use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealCreditRepository, SurrealStore};
use kilat_core::domain::credit::{
    CreditBook, CreditPeriod, CreditRepository, CreditRules, CreditUse, PlanKind, UseState,
    WorkKind,
};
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

fn build_post_use(period: &CreditPeriod, minutes: i64) -> CreditUse {
    period.build_use(
        (WorkKind::Post, RULES.post),
        Utc::now() + Duration::minutes(minutes),
    )
}

async fn count_left(repo: &SurrealCreditRepository, period: &CreditPeriod) -> i64 {
    let uses = repo
        .list_uses(period.id)
        .await
        .expect("The uses are missing.");
    let period = period.clone();
    CreditBook { period, uses }.count_left(Utc::now())
}

#[tokio::test]
async fn take_credits_at_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = Arc::new(SurrealCreditRepository::new(store));
    let workspace_id = Uuid::new_v4();
    let starts = (0..6).map(|_| {
        let repo = repo.clone();
        tokio::spawn(async move {
            let first = RULES.build_trial(Utc::now());
            let period = repo.load_period(workspace_id, &first).await;
            let period = period.expect("The period did not start.");
            let wanted = build_post_use(&period, 3);
            let taken = repo.try_take_credits(workspace_id, &wanted).await;
            (period, taken.expect("The database refused the credits."))
        })
    });
    let mut answers = Vec::new();
    for start in starts.collect::<Vec<_>>() {
        answers.push(start.await.expect("A task stopped."));
    }
    let first = answers[0].0.clone();
    assert!(answers.iter().all(|(period, _)| *period == first));
    assert_eq!(answers.iter().filter(|(_, is_taken)| *is_taken).count(), 3);
    assert_eq!(count_left(&repo, &first).await, 230 - 3 * 74);
}

#[tokio::test]
async fn restore_credits_of_failure() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealCreditRepository::new(store);
    let workspace_id = Uuid::new_v4();
    let first = RULES.build_trial(Utc::now());
    let period = repo
        .load_period(workspace_id, &first)
        .await
        .expect("The period did not start.");
    let (done, failed) = (build_post_use(&period, 3), build_post_use(&period, 3));
    let late = build_post_use(&period, -1);
    for row in [&done, &failed, &late] {
        assert!(repo
            .try_take_credits(workspace_id, row)
            .await
            .expect("The credits were not taken."));
    }
    assert_eq!(count_left(&repo, &period).await, 230 - 2 * 74);
    repo.save_use_end(done.id, true)
        .await
        .expect("The end was not saved.");
    repo.save_use_end(failed.id, false)
        .await
        .expect("The end was not saved.");
    repo.save_use_end(failed.id, true)
        .await
        .expect("The end was not saved.");
    repo.save_use_end(late.id, true)
        .await
        .expect("The end was not saved.");
    assert_eq!(count_left(&repo, &period).await, 230 - 74);
    let uses = repo
        .list_uses(period.id)
        .await
        .expect("The uses were not listed.");
    assert_eq!(uses.len(), 1);
    assert_eq!((uses[0].id, uses[0].state), (done.id, UseState::Used));
}

#[tokio::test]
async fn stop_after_period_end() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealCreditRepository::new(store);
    let workspace_id = Uuid::new_v4();
    let first = RULES.build_trial(Utc::now() - Duration::days(15));
    let period = repo
        .load_period(workspace_id, &first)
        .await
        .expect("The period did not start.");
    let wanted = build_post_use(&period, 3);
    let taken = repo.try_take_credits(workspace_id, &wanted).await;
    assert!(!taken.expect("The credits were not taken."));
    let other = CreditUse {
        period_id: Uuid::new_v4(),
        ..wanted
    };
    let taken = repo.try_take_credits(workspace_id, &other).await;
    assert!(!taken.expect("The credits were not taken."));
}

#[tokio::test]
async fn list_only_near_trials() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealCreditRepository::new(store);
    let (now, near, paid) = (Utc::now(), Uuid::new_v4(), Uuid::new_v4());
    let first = RULES.build_trial(now - Duration::days(11));
    let load = |id| repo.load_period(id, &first);
    let (saved, _) =
        tokio::try_join!(load(near), load(paid)).expect("SurrealDB did not save the period.");
    let late = RULES.build_trial(now);
    repo.load_period(Uuid::new_v4(), &late)
        .await
        .expect("SurrealDB did not save the period.");
    let mut next = RULES.build_trial(now - Duration::days(11));
    next.plan = PlanKind::Starter;
    assert!(repo
        .start_next_period(paid, &next)
        .await
        .expect("SurrealDB did not save the plan."));
    let span = (now + Duration::days(1), now + Duration::days(4));
    let rows = repo
        .list_trials(span)
        .await
        .expect("SurrealDB did not read the trials.");
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].workspace_id, rows[0].period.id), (near, saved.id));
}
