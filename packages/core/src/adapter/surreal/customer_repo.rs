use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;

use super::SurrealStore;
use crate::domain::ai_cost::{AiCost, AiCostRepository};
use crate::domain::customer::{
    CustomerPlan, CustomerRepository, MonthWork, NewAccount, OwnTeam, TimeSpan,
};
use crate::domain::port::Result;

const SAVE_COST: &str = "CREATE ai_costs SET work = $cost.work, dollars = $cost.dollars, \
    workspace_id = $cost.workspace_id, created_at = time::now(), \
    account_id = IF $cost.workspace_id { fn::find_account($cost.workspace_id) } RETURN NONE";

const OWN_ACCOUNTS: &str = "LET $people = (SELECT VALUE <string>record::id(id) FROM people
        WHERE email IN $team.emails AND confirmed_at);
    LET $own = array::append((SELECT VALUE fn::find_account(tenant_id) FROM memberships
        WHERE person_id IN $people AND role = 'owner'), $team.catalog_id);";

const FIRST_ACCOUNT: &str = "
    LET $rows = (SELECT id, created_at FROM tenants WHERE !account_id
        AND <string>record::id(id) NOT IN $own
        AND <string>record::id(id) IN (SELECT VALUE tenant_id FROM memberships WHERE role = 'owner')
        AND !record::exists(type::record('moves', <string>record::id(id)))
        ORDER BY created_at LIMIT 1);
    RETURN $rows.created_at;";

const LIST_ACCOUNTS: &str = "
    LET $rows = (SELECT id, created_at FROM tenants WHERE !account_id
        AND created_at >= <datetime>$from AND created_at < <datetime>$to
        AND <string>record::id(id) NOT IN $own
        AND !record::exists(type::record('moves', <string>record::id(id)))
        ORDER BY created_at);
    LET $found = $rows.map(|$row: any| fn::read_customer($row.id, $row.created_at));
    RETURN $found.filter(|$row: any| $row != NONE);";

const LIST_PLANS: &str = "
    SELECT plan, status, created_at, ends_at, trial_ends_at FROM subscriptions
        WHERE <string>record::id(id) NOT IN $own;";

const LOAD_WORK: &str = "
    LET $brands = array::concat($own, (SELECT VALUE <string>record::id(id) FROM tenants
        WHERE account_id IN $own));
    LET $costs = (SELECT VALUE dollars FROM ai_costs WHERE created_at >= <datetime>$from
        AND created_at < <datetime>$to AND account_id NOT IN $own);
    RETURN {
        posts: count((SELECT VALUE id FROM posts WHERE state = 'ready' AND !moved
            AND created_at >= <datetime>$from AND created_at < <datetime>$to
            AND workspace_id NOT IN $brands)),
        ai_dollars: IF array::len($costs) > 0 { math::sum($costs) }
    };";

pub struct SurrealCustomerRepository {
    store: SurrealStore,
}

impl SurrealCustomerRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl AiCostRepository for SurrealCustomerRepository {
    async fn save_cost(&self, cost: &AiCost) -> Result<()> {
        self.store.run(SAVE_COST, json!({ "cost": cost })).await
    }
}

#[async_trait]
impl CustomerRepository for SurrealCustomerRepository {
    async fn find_first_account(&self, team: &OwnTeam) -> Result<Option<DateTime<Utc>>> {
        let query = format!("{OWN_ACCOUNTS}{FIRST_ACCOUNT}");
        self.store.find_row(&query, json!({ "team": team })).await
    }

    async fn list_new_accounts(
        &self,
        team: &OwnTeam,
        (from, to): TimeSpan,
    ) -> Result<Vec<NewAccount>> {
        let query = format!("{OWN_ACCOUNTS}{LIST_ACCOUNTS}");
        let vars = json!({ "team": team, "from": from, "to": to });
        self.store.load_rows(&query, vars).await
    }

    async fn list_customer_plans(&self, team: &OwnTeam) -> Result<Vec<CustomerPlan>> {
        let query = format!("{OWN_ACCOUNTS}{LIST_PLANS}");
        self.store.load_rows(&query, json!({ "team": team })).await
    }

    async fn load_month_work(&self, team: &OwnTeam, (from, to): TimeSpan) -> Result<MonthWork> {
        let query = format!("{OWN_ACCOUNTS}{LOAD_WORK}");
        let vars = json!({ "team": team, "from": from, "to": to });
        let found = self.store.find_row(&query, vars).await?;
        Ok(found.unwrap_or_default())
    }
}
