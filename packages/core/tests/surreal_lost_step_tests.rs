use chrono::Utc;
use kilat_core::adapter::surreal::{
    SurrealAccountRepository, SurrealConfig, SurrealMoveRepository, SurrealStore,
};
use kilat_core::application::account_move::{build_moved, MovedWorkspace};
use kilat_core::domain::second_step::{SecondStepRepository, StepStart};
use serde_json::json;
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

fn build_row() -> MovedWorkspace {
    let now = Utc::now();
    let build_person = |id: &str, has_second_step: bool| {
        json!({
            "id": id, "email": format!("{id}@example.com"), "password_hash": "00:11",
            "is_confirmed": true, "is_closed": false, "has_second_step": has_second_step,
            "created_at": now
        })
    };
    let old = json!({
        "id": Uuid::new_v4(), "time_zone": "Europe/Berlin", "created_at": now, "waiting": {},
        "people": [build_person("mara", true), build_person("tom", false)]
    });
    let old = serde_json::from_value(old).expect("The old workspace did not load.");
    build_moved(&old).expect("The workspace has a person.")
}

#[tokio::test]
async fn show_lost_step() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let row = build_row();
    let moves = SurrealMoveRepository::new(store.clone());
    let steps = SurrealAccountRepository::new(store);
    let [mara, tom] = [row.people[0].id, row.people[1].id];
    moves.save_workspace(&row).await?;
    moves.save_workspace(&row).await?;
    let step = steps.find_second_step(mara).await?.unwrap_or_default();
    assert!(step.is_lost && step.started_at.is_none());
    assert_eq!(steps.find_second_step(tom).await?, None);
    steps.save_next_secret(mara, "one").await?;
    let step = steps.find_second_step(mara).await?.unwrap_or_default();
    assert!(step.is_lost, "The card went away before the first code.");
    let start = StepStart {
        secret: "one".to_string(),
        turn: 10,
        spare_codes: Vec::new(),
    };
    assert!(steps.start_next_secret(mara, &start).await?);
    let step = steps.find_second_step(mara).await?.unwrap_or_default();
    assert!(!step.is_lost && step.started_at.is_some());
    steps.delete_second_step(mara).await?;
    moves.save_workspace(&row).await?;
    steps.hide_lost_step(mara).await?;
    moves.save_workspace(&row).await?;
    let step = steps.find_second_step(mara).await?.unwrap_or_default();
    assert!(!step.is_lost);
    steps.hide_lost_step(tom).await?;
    assert_eq!(steps.find_second_step(tom).await?, None);
    Ok(())
}
