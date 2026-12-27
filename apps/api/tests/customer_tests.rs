#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use kilat_api::http::AppState;
use kilat_core::adapter::memory::MemoryCustomerRepository;
use kilat_core::domain::ai_cost::{AiCost, AiTask, AiWork};
use kilat_core::domain::customer::{CustomerStep, NewAccount};
use kilat_core::domain::customer_month::CustomerMonth;
use serde_json::{json, Value};

use common::account_world::{AccountWorld, Answer, TEAM_EMAIL};

const PAGE: &str = "/admin/customers";

struct TeamDesk {
    world: AccountWorld,
    customers: Arc<MemoryCustomerRepository>,
    cookie: String,
}

fn build_account(number: usize, created_at: DateTime<Utc>, steps: usize) -> NewAccount {
    NewAccount {
        email: Some(format!("person{number}@example.com")),
        created_at,
        seen_at: Some(created_at + Duration::minutes(i64::try_from(number).unwrap())),
        trial_ends_at: None,
        steps: CustomerStep::ALL[..steps].to_vec(),
    }
}

impl TeamDesk {
    async fn build() -> Self {
        let mut world = AccountWorld::build().await;
        let customers = Arc::new(MemoryCustomerRepository::default());
        let state: &mut AppState = Arc::get_mut(&mut world.state).unwrap();
        state.accounts.customers = customers.clone();
        let cookie = world.create_person_session(TEAM_EMAIL).await;
        world.accept_email_link(TEAM_EMAIL, &cookie).await;
        Self {
            world,
            customers,
            cookie,
        }
    }

    async fn load(&self, path: &str) -> Answer {
        let call = (Method::GET, path);
        self.world.send(call, Some(&self.cookie), Value::Null).await
    }

    fn save_accounts(&self, created_at: DateTime<Utc>, steps: &[usize]) {
        let accounts = steps.iter().enumerate();
        let accounts = accounts.map(|(number, steps)| build_account(number, created_at, *steps));
        self.customers.accounts.lock().unwrap().extend(accounts);
    }
}

fn find_old_month(months: usize) -> CustomerMonth {
    let now = CustomerMonth::build(Utc::now());
    (0..months).fold(now, |month, _| month.find_previous())
}

#[tokio::test]
async fn hide_page_from_customers() {
    let desk = TeamDesk::build().await;
    let owner = desk.world.create_person_session("ana@example.com").await;
    desk.world
        .accept_email_link("ana@example.com", &owner)
        .await;
    for path in [PAGE, "/admin/customers/lost?month=2026-01"] {
        for cookie in [None, Some(owner.as_str())] {
            let answer = desk.world.send((Method::GET, path), cookie, Value::Null);
            assert_eq!(answer.await.status, StatusCode::NOT_FOUND, "{path}");
        }
        assert_eq!(desk.load(path).await.status, StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn show_biggest_loss() {
    let desk = TeamDesk::build().await;
    let month = find_old_month(3);
    let (start, _) = month.get_span();
    desk.save_accounts(start, &[1, 2, 3, 4, 4, 4, 5, 5, 5, 5]);
    let cost = AiCost {
        task: AiTask {
            work: AiWork::Post,
            workspace_id: None,
        },
        dollars: 0.5,
    };
    desk.customers.costs.lock().unwrap().push(cost);
    *desk.customers.posts.lock().unwrap() = 7;
    let view = desk.load(&format!("{PAGE}?month={month}")).await.json;
    let counts: Vec<i64> = (0..5)
        .map(|row| view["steps"][row]["count"].as_i64().unwrap())
        .collect();
    assert_eq!(counts, [10, 9, 8, 7, 4]);
    assert_eq!(view["loss"], json!({ "step": "planned", "count": 3 }));
    assert_eq!(
        (&view["ai_dollars"], &view["posts"]),
        (&json!(0.5), &json!(7))
    );
    assert_eq!(view["previous"], Value::Null);
    assert_eq!(view["next"], json!(month.find_next().to_string()));
    assert_eq!(view["has_open_trials"], json!(false));
}

#[tokio::test]
async fn list_lost_people() {
    let desk = TeamDesk::build().await;
    let month = find_old_month(3);
    desk.save_accounts(month.get_span().0, &[1, 2, 3, 4, 4, 4, 5, 5, 5, 5]);
    let lost = desk.load(&format!("{PAGE}/lost?month={month}")).await.json;
    let emails: Vec<&str> = lost
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["email"].as_str().unwrap())
        .collect();
    let wanted = [
        "person5@example.com",
        "person4@example.com",
        "person3@example.com",
    ];
    assert_eq!(emails, wanted);
}

#[tokio::test]
async fn count_payer_without_post() {
    let desk = TeamDesk::build().await;
    let month = find_old_month(3);
    desk.save_accounts(month.get_span().0, &[2; 10]);
    let paid = vec![CustomerStep::Brand, CustomerStep::Paid];
    desk.customers.accounts.lock().unwrap()[2].steps = paid;
    let view = desk.load(&format!("{PAGE}?month={month}")).await.json;
    let steps = view["steps"].as_array().unwrap();
    let counts: Vec<_> = steps.iter().map(|row| row["count"].clone()).collect();
    assert_eq!(counts, [10, 10, 1, 1, 1]);
    let lost = desk.load(&format!("{PAGE}/lost?month={month}")).await.json;
    assert_eq!(lost.as_array().unwrap().len(), 9);
}

#[tokio::test]
async fn hide_small_loss() {
    let desk = TeamDesk::build().await;
    let month = find_old_month(3);
    desk.save_accounts(month.get_span().0, &[1; 9]);
    let view = desk.load(&format!("{PAGE}?month={month}")).await.json;
    assert_eq!(view["loss"], Value::Null);
    let lost = desk.load(&format!("{PAGE}/lost?month={month}")).await.json;
    assert_eq!(lost, json!([]));
}

#[tokio::test]
async fn open_month_without_trials() {
    let desk = TeamDesk::build().await;
    let now = CustomerMonth::build(Utc::now()).to_string();
    assert_eq!(desk.load(PAGE).await.json["month"], json!(now));
    let (last, old) = (find_old_month(1), find_old_month(2));
    desk.save_accounts(old.get_span().0, &[1]);
    desk.save_accounts(last.get_span().0, &[1]);
    {
        let mut accounts = desk.customers.accounts.lock().unwrap();
        accounts[1].trial_ends_at = Some(Utc::now() + Duration::days(1));
    }
    let view = desk.load(PAGE).await.json;
    assert_eq!(view["month"], json!(old.to_string()));
    let view = desk.load(&format!("{PAGE}?month={last}")).await.json;
    assert_eq!(view["has_open_trials"], json!(true));
    let next = find_old_month(0).find_next();
    for month in ["2026", next.to_string().as_str()] {
        let answer = desk.load(&format!("{PAGE}?month={month}")).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{month}");
    }
}
