use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::credit::{CreditPeriod, CreditRepository, CreditUse};
use crate::domain::error::DomainError;
use crate::domain::port::Result;

const MAX_TRIES: u32 = 8;
const PAUSE: Duration = Duration::from_millis(20);
const PERIOD_FIELDS: &str = "period_id AS id, plan, starts_at, ends_at, granted";

const START_PERIOD: &str = "RETURN {
    LET $row = type::record('credit_periods', $workspace_id);
    IF !record::exists($row) {
        CREATE $row SET period_id = $first.id, plan = $first.plan, granted = $first.granted,
            starts_at = <datetime>$first.starts_at, ends_at = <datetime>$first.ends_at;
    };
    RETURN 1;
}";
const TAKE_CREDITS: &str = "RETURN {
    LET $row = type::record('credit_periods', $workspace_id);
    LET $period = (SELECT * FROM ONLY $row);
    LET $used = math::sum((SELECT VALUE amount FROM credit_uses WHERE period_id = $wanted.period_id
        AND (state = 'used' OR (state = 'held' AND held_until > time::now()))));
    IF $period.period_id != $wanted.period_id OR $period.ends_at <= time::now()
        OR $period.granted - $used < $wanted.amount { RETURN 0; };
    UPDATE $row SET turns = (turns ?? 0) + 1 RETURN NONE;
    CREATE type::record('credit_uses', <uuid>$wanted.id) SET
        workspace_id = $workspace_id, period_id = $wanted.period_id, work = $wanted.work,
        amount = $wanted.amount, state = 'held', held_until = <datetime>$wanted.held_until,
        taken_at = time::now();
    RETURN 1;
}";
const SAVE_END: &str = "UPDATE type::record('credit_uses', <uuid>$id) SET \
    state = IF $is_done AND held_until > time::now() { 'used' } ELSE { 'returned' } \
    WHERE state = 'held' RETURN NONE";

pub struct SurrealCreditRepository {
    store: SurrealStore,
}

fn is_conflict(error: &DomainError) -> bool {
    error.to_string().to_lowercase().contains("conflict")
}

impl SurrealCreditRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }

    async fn run_block(&self, query: &str, vars: &Value) -> Result<i64> {
        let mut tries = 1;
        loop {
            match self.store.load_count(query, vars.clone()).await {
                Err(error) if is_conflict(&error) && tries < MAX_TRIES => {
                    tokio::time::sleep(PAUSE * tries).await;
                    tries += 1;
                }
                answer => return answer,
            }
        }
    }
}

#[async_trait]
impl CreditRepository for SurrealCreditRepository {
    async fn load_period(&self, workspace_id: Uuid, first: &CreditPeriod) -> Result<CreditPeriod> {
        let vars = json!({ "workspace_id": workspace_id, "first": first });
        let query =
            format!("SELECT {PERIOD_FIELDS} FROM type::record('credit_periods', $workspace_id)");
        if let Some(period) = self.store.find_row(&query, vars.clone()).await? {
            return Ok(period);
        }
        self.run_block(START_PERIOD, &vars).await?;
        let started = self.store.find_row(&query, vars).await?;
        started.ok_or_else(|| DomainError::NotFound(format!("credits of {workspace_id}")))
    }

    async fn list_uses(&self, period_id: Uuid) -> Result<Vec<CreditUse>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM credit_uses WHERE period_id = $period_id \
                AND state != 'returned'"
        );
        let vars = json!({ "period_id": period_id });
        self.store.load_rows(&query, vars).await
    }

    async fn try_take_credits(&self, workspace_id: Uuid, wanted: &CreditUse) -> Result<bool> {
        let vars = json!({ "workspace_id": workspace_id, "wanted": wanted });
        Ok(self.run_block(TAKE_CREDITS, &vars).await? == 1)
    }

    async fn save_use_end(&self, use_id: Uuid, is_done: bool) -> Result<()> {
        let vars = json!({ "id": use_id, "is_done": is_done });
        self.store.run(SAVE_END, vars).await
    }
}
