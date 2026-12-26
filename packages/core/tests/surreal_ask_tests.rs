use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealCreditRepository, SurrealStore};
use kilat_core::domain::plan_ask::{AskMail, PlanAsk, PlanAskRepository};
use uuid::Uuid;

async fn connect_asks() -> Option<SurrealCreditRepository> {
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
    Some(SurrealCreditRepository::new(store))
}

fn build_ask(person: u128) -> PlanAsk {
    PlanAsk {
        workspace_id: Uuid::from_u128(1),
        person_id: Uuid::from_u128(person),
        asked_at: Utc::now(),
        idea: Some("Fresh beans".to_string()),
        request: serde_json::json!({ "idea": "Fresh beans" }),
        is_open: true,
    }
}

#[tokio::test]
async fn close_ask_one_time() {
    let Some(asks) = connect_asks().await else {
        return;
    };
    let ask = build_ask(2);
    for ask in [&build_ask(2), &ask, &build_ask(3)] {
        asks.save_ask(ask).await.expect("The request did not save.");
    }
    let empty = PlanAsk {
        idea: None,
        ..build_ask(4)
    };
    let last = asks.save_ask(&empty).await;
    last.expect("The request did not save.");
    let closed = PlanAsk {
        is_open: false,
        ..build_ask(5)
    };
    let saved = asks.save_ask(&closed).await;
    saved.expect("The request did not save.");
    let last = asks.find_last_idea(ask.workspace_id).await;
    let last = last.expect("The idea did not load.");
    assert_eq!(last.map(|ask| ask.person_id), Some(Uuid::from_u128(3)));
    let since = Utc::now() - Duration::days(1);
    let open = asks.list_open_asks(since).await;
    assert_eq!(open.expect("The requests did not load.").len(), 3);
    let found = asks.find_ask(ask.workspace_id, ask.person_id).await;
    assert_eq!(found.expect("The request did not load."), Some(ask.clone()));
    for is_first in [true, false] {
        let closed = asks.try_close_ask(&ask).await;
        assert_eq!(closed.expect("The request did not close."), is_first);
    }
    let open = asks.list_open_asks(since).await;
    assert_eq!(open.expect("The requests did not load.").len(), 2);
}

#[tokio::test]
async fn take_one_mail_each_day() {
    let Some(asks) = connect_asks().await else {
        return;
    };
    let workspace_id = Uuid::from_u128(1);
    let sent_at = Utc::now();
    let mail = AskMail {
        person_id: Uuid::from_u128(2),
        day: sent_at.date_naive(),
        sent_at,
    };
    let (first, second) = tokio::join!(
        asks.try_take_mail(workspace_id, &mail),
        asks.try_take_mail(workspace_id, &mail)
    );
    let first = first.expect("The first email did not save.");
    assert_ne!(first, second.expect("The second email did not save."));
    let found = asks.find_mail(workspace_id).await;
    assert_eq!(found.expect("The email did not load."), Some(mail.clone()));
    let next = AskMail {
        day: mail.day + Duration::days(1),
        ..mail
    };
    let taken = asks.try_take_mail(workspace_id, &next).await;
    assert!(taken.expect("The next email did not save."));
    let deleted = asks.delete_mail(workspace_id).await;
    deleted.expect("The email did not delete.");
    let found = asks.find_mail(workspace_id).await;
    assert_eq!(found.expect("The email did not load."), None);
}
