use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::port::Result;
use crate::domain::second_step::{SecondStep, SecondStepRepository, StepStart};

impl MemoryAccountRepository {
    fn save_open_step(
        &self,
        person_id: Uuid,
        change: impl FnOnce(&mut SecondStep) -> bool,
    ) -> bool {
        let mut steps = lock(&self.steps);
        let open = steps.get_mut(&person_id);
        open.filter(|step| step.started_at.is_some())
            .is_some_and(change)
    }
}

#[async_trait]
impl SecondStepRepository for MemoryAccountRepository {
    async fn find_second_step(&self, person_id: Uuid) -> Result<Option<SecondStep>> {
        Ok(lock(&self.steps).get(&person_id).cloned())
    }

    async fn save_next_secret(&self, person_id: Uuid, secret: &str) -> Result<()> {
        let mut steps = lock(&self.steps);
        let step = steps.entry(person_id).or_default();
        step.next_secret = Some(secret.to_string());
        step.next_secret_at = Some(Utc::now());
        Ok(())
    }

    async fn start_next_secret(&self, person_id: Uuid, start: &StepStart) -> Result<bool> {
        let mut steps = lock(&self.steps);
        let waiting = steps
            .get_mut(&person_id)
            .filter(|step| step.next_secret.as_ref() == Some(&start.secret));
        let Some(step) = waiting else {
            return Ok(false);
        };
        step.secret = step.next_secret.take();
        step.next_secret_at = None;
        step.is_lost = false;
        step.started_at = step.started_at.or_else(|| Some(Utc::now()));
        step.last_turn = start.turn;
        step.spare_codes.clone_from(&start.spare_codes);
        Ok(true)
    }

    async fn save_spare_codes(&self, person_id: Uuid, codes: &[String]) -> Result<bool> {
        Ok(self.save_open_step(person_id, |step| {
            step.spare_codes = codes.to_vec();
            true
        }))
    }

    async fn take_step_turn(&self, person_id: Uuid, turn: i64) -> Result<bool> {
        Ok(self.save_open_step(person_id, |step| {
            let is_new = step.last_turn < turn;
            step.last_turn = step.last_turn.max(turn);
            is_new
        }))
    }

    async fn take_spare_code(&self, person_id: Uuid, code: &str) -> Result<bool> {
        Ok(self.save_open_step(person_id, |step| {
            let count = step.spare_codes.len();
            step.spare_codes.retain(|spare| spare != code);
            step.spare_codes.len() < count
        }))
    }

    async fn hide_lost_step(&self, person_id: Uuid) -> Result<()> {
        if let Some(step) = lock(&self.steps).get_mut(&person_id) {
            step.is_lost = false;
        }
        Ok(())
    }

    async fn delete_second_step(&self, person_id: Uuid) -> Result<()> {
        lock(&self.steps).remove(&person_id);
        Ok(())
    }
}
