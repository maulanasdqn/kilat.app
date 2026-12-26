use async_trait::async_trait;
use serde_json::{json, Value};
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealAccountRepository;
use crate::domain::port::Result;
use crate::domain::second_step::{SecondStep, SecondStepRepository, StepStart};

const FIND_STEP: &str =
    "SELECT secret, next_secret, next_secret_at, started_at, last_turn ?? 0 AS last_turn, \
    is_lost ?? false AS is_lost, \
    spare_codes ?? [] AS spare_codes FROM type::record('second_steps', <uuid>$id)";
const SAVE_SECRET: &str = "UPSERT type::record('second_steps', <uuid>$id) \
    SET next_secret = $secret, next_secret_at = time::now() RETURN VALUE true";
const START_SECRET: &str = "UPDATE type::record('second_steps', <uuid>$id) SET \
    secret = $secret, next_secret = NONE, next_secret_at = NONE, is_lost = false, started_at = started_at ?? time::now(), \
    last_turn = $turn, spare_codes = $codes \
    WHERE next_secret = $secret RETURN VALUE true";
const SAVE_CODES: &str = "UPDATE type::record('second_steps', <uuid>$id) \
    SET spare_codes = $codes WHERE started_at RETURN VALUE true";
const TAKE_TURN: &str = "UPDATE type::record('second_steps', <uuid>$id) \
    SET last_turn = $turn WHERE started_at AND last_turn < $turn RETURN VALUE true";
const TAKE_CODE: &str = "UPDATE type::record('second_steps', <uuid>$id) \
    SET spare_codes -= $code WHERE started_at AND $code IN spare_codes RETURN VALUE true";
const HIDE_LOST: &str = "UPDATE type::record('second_steps', <uuid>$id) \
    SET is_lost = false RETURN NONE";
const DELETE_STEP: &str = "DELETE type::record('second_steps', <uuid>$id) RETURN NONE";

impl SurrealAccountRepository {
    async fn save_step(&self, query: &str, vars: Value) -> Result<bool> {
        let save = || self.store.load_rows::<bool>(query, vars.clone());
        let saved = try_conflict_again(save).await?;
        Ok(!saved.is_empty())
    }
}

#[async_trait]
impl SecondStepRepository for SurrealAccountRepository {
    async fn find_second_step(&self, person_id: Uuid) -> Result<Option<SecondStep>> {
        let vars = json!({ "id": person_id });
        self.store.find_row(FIND_STEP, vars).await
    }

    async fn save_next_secret(&self, person_id: Uuid, secret: &str) -> Result<()> {
        let vars = json!({ "id": person_id, "secret": secret });
        self.save_step(SAVE_SECRET, vars).await.map(|_| ())
    }

    async fn start_next_secret(&self, person_id: Uuid, start: &StepStart) -> Result<bool> {
        let vars = json!({
            "id": person_id,
            "secret": start.secret,
            "turn": start.turn,
            "codes": start.spare_codes,
        });
        self.save_step(START_SECRET, vars).await
    }

    async fn save_spare_codes(&self, person_id: Uuid, codes: &[String]) -> Result<bool> {
        let vars = json!({ "id": person_id, "codes": codes });
        self.save_step(SAVE_CODES, vars).await
    }

    async fn take_step_turn(&self, person_id: Uuid, turn: i64) -> Result<bool> {
        let vars = json!({ "id": person_id, "turn": turn });
        self.save_step(TAKE_TURN, vars).await
    }

    async fn take_spare_code(&self, person_id: Uuid, code: &str) -> Result<bool> {
        let vars = json!({ "id": person_id, "code": code });
        self.save_step(TAKE_CODE, vars).await
    }

    async fn hide_lost_step(&self, person_id: Uuid) -> Result<()> {
        self.store.run(HIDE_LOST, json!({ "id": person_id })).await
    }

    async fn delete_second_step(&self, person_id: Uuid) -> Result<()> {
        self.store
            .run(DELETE_STEP, json!({ "id": person_id }))
            .await
    }
}
