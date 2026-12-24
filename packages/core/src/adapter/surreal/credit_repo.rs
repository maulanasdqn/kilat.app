use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::credit::{CreditPeriod, CreditRepository, CreditUse, OwnedPeriod};
use crate::domain::error::DomainError;
use crate::domain::port::Result;

const MAX_TRIES: u32 = 8;
const PAUSE: Duration = Duration::from_millis(20);
const PERIOD_FIELDS: &str = "period_id AS id, plan, starts_at, ends_at, granted, open_until";

const START_PERIOD: &str = "RETURN {
    LET $row = type::record('credit_periods', $workspace_id);
    IF !record::exists($row) {
        CREATE $row SET period_id = $first.id, plan = $first.plan, granted = $first.granted,
            starts_at = <datetime>$first.starts_at, ends_at = <datetime>$first.ends_at;
    };
    RETURN 1;
}";
const START_NEXT: &str = "RETURN {
    LET $row = type::record('credit_periods', $workspace_id);
    LET $old = (SELECT plan, starts_at FROM ONLY $row);
    IF $old.plan != NONE AND $old.plan != 'trial' AND $old.starts_at >= <datetime>$next.starts_at {
        RETURN 0;
    };
    UPSERT $row SET period_id = $next.id, plan = $next.plan, granted = $next.granted,
        starts_at = <datetime>$next.starts_at, ends_at = <datetime>$next.ends_at,
        open_until = <datetime>($next.open_until ?? $next.ends_at);
    RETURN 1;
}";
const SAVE_MOMENT: &str = "UPDATE credit_periods SET open_until = <datetime>$open_until \
    WHERE period_id = $period_id RETURN NONE";
const TAKE_CREDITS: &str = "RETURN {
    LET $row = type::record('credit_periods', $workspace_id);
    LET $period = (SELECT * FROM ONLY $row);
    LET $used = math::sum((SELECT VALUE amount FROM credit_uses WHERE period_id = $wanted.period_id
        AND (state = 'used' OR (state = 'held' AND held_until > time::now()))));
    IF $period.period_id != $wanted.period_id OR ($period.open_until ?? $period.ends_at) <= time::now()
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
        if let Some(period) = self.find_period(workspace_id).await? {
            return Ok(period);
        }
        let vars = json!({ "workspace_id": workspace_id, "first": first });
        self.run_block(START_PERIOD, &vars).await?;
        let started = self.find_period(workspace_id).await?;
        started.ok_or_else(|| DomainError::NotFound(format!("credits of {workspace_id}")))
    }

    async fn find_period(&self, workspace_id: Uuid) -> Result<Option<CreditPeriod>> {
        let query =
            format!("SELECT {PERIOD_FIELDS} FROM type::record('credit_periods', $workspace_id)");
        let vars = json!({ "workspace_id": workspace_id });
        self.store.find_row(&query, vars).await
    }

    async fn list_trials(&self, span: (DateTime<Utc>, DateTime<Utc>)) -> Result<Vec<OwnedPeriod>> {
        let query = format!(
            "SELECT {PERIOD_FIELDS}, record::id(id) AS workspace_id FROM credit_periods \
             WHERE plan = 'trial' AND ends_at > <datetime>$from AND ends_at <= <datetime>$until"
        );
        let vars = json!({ "from": span.0, "until": span.1 });
        self.store.load_rows(&query, vars).await
    }

    async fn start_next_period(&self, workspace_id: Uuid, next: &CreditPeriod) -> Result<bool> {
        let vars = json!({ "workspace_id": workspace_id, "next": next });
        Ok(self.run_block(START_NEXT, &vars).await? == 1)
    }

    async fn save_last_moment(&self, period_id: Uuid, open_until: DateTime<Utc>) -> Result<()> {
        let vars = json!({ "period_id": period_id, "open_until": open_until });
        self.store.run(SAVE_MOMENT, vars).await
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
