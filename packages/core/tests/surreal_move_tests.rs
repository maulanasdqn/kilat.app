use chrono::Utc;
use kilat_core::adapter::surreal::{
    SurrealAccountRepository, SurrealConfig, SurrealCreditRepository, SurrealMoveRepository,
    SurrealStore,
};
use kilat_core::application::account_move::{build_moved, MovedWorkspace};
use kilat_core::domain::account::{AccountDraft, SessionDraft};
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::credit::CreditRepository;
use kilat_core::domain::mail_choice::{MailChoiceRepository, MailKind};
use kilat_core::domain::move_sheet::MoveSheetRepository;
use kilat_core::domain::old_account::{MoveResult, OldWorkspace};
use kilat_core::infrastructure::password_vault::PasswordVault;
use serde_json::json;
use uuid::Uuid;

const OLD_HASH: &str = "00112233445566778899aabbccddeeff:5386d85f2f1a29c9edf617148758ec30\
e0f45e1a4d221bda0ba016e3de32e13df34c457a0d5081e225627d142bff5b68666d4f516920eb08445517e83ee14934";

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

fn build_old(left: i64) -> OldWorkspace {
    let now = Utc::now();
    let row = json!({
        "id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0001", "time_zone": "Europe/Berlin",
        "created_at": now,
        "people": [{"id": "aB3xK9", "email": "Mara@Example.com", "password_hash": OLD_HASH,
            "is_confirmed": true, "is_closed": false, "has_second_step": false, "created_at": now},
            {"id": "cD4yL0", "email": "tom@example.com", "password_hash": OLD_HASH, "role": "editor",
            "is_confirmed": true, "is_closed": false, "has_second_step": false, "created_at": now}],
        "brand": {"name": "North Roast", "about": "We roast coffee beans.", "rivals": ["Blue Cup"]},
        "credits": {"id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0002", "plan": "starter",
            "starts_at": now, "ends_at": now + chrono::Duration::days(20), "granted": 200, "left": left},
        "subscription": {"created_at": now, "customer_id": "cus_1", "subscription_id": "sub_1",
            "item_id": "si_1", "plan": "starter", "status": "active", "starts_at": now,
            "ends_at": now + chrono::Duration::days(20), "is_ending": false},
        "open_until": null, "waiting": {"empty_drafts": 3}
    });
    serde_json::from_value(row).expect("The old workspace did not load.")
}

fn build_row(left: i64) -> MovedWorkspace {
    build_moved(&build_old(left)).expect("The workspace has a person.")
}

#[tokio::test]
async fn move_workspace_again() {
    let Some(store) = connect_store().await else {
        return;
    };
    let moves = SurrealMoveRepository::new(store.clone());
    for left in [140, 90] {
        let row = build_row(left);
        let result = moves.save_workspace(&row).await;
        assert_eq!(result.expect("The move stopped."), MoveResult::Moved);
        let numbers = moves.count_numbers(row.id).await;
        assert_eq!(numbers.expect("The count stopped."), row.numbers);
    }
    let credits = SurrealCreditRepository::new(store);
    let period = credits.find_period(build_row(0).id).await;
    let period = period.expect("The credits did not load.");
    let period = period.map(|period| (period.granted, period.used_before));
    assert_eq!(period, Some((90, 110)));
}

#[tokio::test]
async fn open_moved_account() {
    let Some(store) = connect_store().await else {
        return;
    };
    let row = build_row(140);
    let moves = SurrealMoveRepository::new(store.clone());
    moves.save_workspace(&row).await.expect("The move stopped.");
    let accounts = SurrealAccountRepository::new(store);
    let person = accounts.find_person("mara@example.com").await;
    let person = person.expect("The person did not load.");
    let person = person.expect("The person did not move.");
    let vault = PasswordVault::build().expect("The vault did not build.");
    let hash = Some(person.password_hash.as_str());
    let is_right = vault.is_password_match("Kopi filter 2026", hash).await;
    assert!(is_right.expect("The check failed."));
    let draft = SessionDraft {
        person_id: person.id,
        token_hash: "token".to_string(),
        expires_at: Utc::now() + chrono::Duration::days(1),
    };
    let saved = accounts.save_session(&draft).await;
    saved.expect("The session did not start.");
    let session = accounts.find_session("token").await;
    let session = session.expect("The session did not load.");
    assert_eq!(session.map(|found| found.tenant.id), Some(row.id));
    let again = moves.save_workspace(&row).await;
    assert_eq!(again.expect("The move stopped."), MoveResult::Opened);
}

#[tokio::test]
async fn hide_mail_before_login() {
    let Some(store) = connect_store().await else {
        return;
    };
    let row = build_row(140);
    let moves = SurrealMoveRepository::new(store.clone());
    moves.save_workspace(&row).await.expect("The move stopped.");
    let accounts = SurrealAccountRepository::new(store);
    let now = Utc::now();
    let count_readers = || async {
        let bills = accounts.list_bill_readers(row.id).await;
        let daily = accounts.list_daily_readers(now).await;
        let bills = bills.expect("The owners did not load.");
        (bills.len(), daily.expect("The readers did not load.").len())
    };
    assert_eq!(count_readers().await, (0, 0));
    for (place, person) in row.people.iter().enumerate() {
        let found = accounts.find_mail_person(person.id).await;
        let found = found.expect("The search failed.").expect("Nobody is here.");
        assert!(!found.can_get_mail(MailKind::Due));
        let token = format!("token {place}");
        let draft = SessionDraft {
            person_id: person.id,
            token_hash: token.clone(),
            expires_at: now + chrono::Duration::days(1),
        };
        let saved = accounts.save_session(&draft).await;
        saved.expect("The session did not start.");
        let session = accounts.find_session(&token).await;
        let session = session.expect("The session did not load.");
        assert_eq!(session.map(|found| found.role), Some(person.role));
    }
    assert_eq!(count_readers().await, (1, 2));
}

#[tokio::test]
async fn reject_opened_workspace() {
    let Some(store) = connect_store().await else {
        return;
    };
    let moves = SurrealMoveRepository::new(store);
    let row = build_row(140);
    moves.save_workspace(&row).await.expect("The move stopped.");
    let seen = moves.save_seen(row.id, row.people[0].id).await;
    seen.expect("The visit did not save.");
    let result = moves.save_workspace(&build_row(10)).await;
    assert_eq!(result.expect("The move stopped."), MoveResult::Opened);
    let numbers = moves.count_numbers(row.id).await;
    assert_eq!(numbers.expect("The count stopped.").credits, 140);
}

#[tokio::test]
async fn reject_used_email() {
    let Some(store) = connect_store().await else {
        return;
    };
    let accounts = SurrealAccountRepository::new(store.clone());
    let draft = AccountDraft {
        email: "mara@example.com".to_string(),
        password_hash: "own".to_string(),
    };
    let person = accounts.create_account(&draft).await;
    person.expect("The account did not start.");
    let moves = SurrealMoveRepository::new(store);
    let result = moves.save_workspace(&build_row(140)).await;
    assert_eq!(result.expect("The move stopped."), MoveResult::EmailInUse);
    let kept = accounts.find_person("mara@example.com").await;
    let kept = kept.expect("The person did not load.");
    assert_eq!(
        kept.map(|person| person.password_hash),
        Some("own".to_string())
    );
}

#[tokio::test]
async fn show_move_one_time() {
    let Some(store) = connect_store().await else {
        return;
    };
    let (row, moves) = (build_row(140), SurrealMoveRepository::new(store));
    let load = || async {
        let sheet = moves.find_sheet(row.id).await;
        sheet.expect("The sheet did not load.")
    };
    assert_eq!(load().await, None);
    moves.save_workspace(&row).await.expect("The move stopped.");
    let person_id = row.people[0].id;
    let sheet = load().await.expect("The sheet is missing.");
    assert!(!sheet.is_new(person_id));
    let saved = moves.save_numbers(row.id, row.numbers).await;
    saved.expect("The numbers did not save.");
    let sheet = load().await.expect("The sheet is missing.");
    assert_eq!(
        (sheet.before, sheet.after),
        (row.numbers, Some(row.numbers))
    );
    assert!(sheet.is_new(person_id));
    let saved = moves.save_seen(row.id, person_id).await;
    saved.expect("The visit did not save.");
    let sheet = load().await.expect("The sheet is missing.");
    assert!(!sheet.is_new(person_id) && sheet.is_new(row.people[1].id));
}
