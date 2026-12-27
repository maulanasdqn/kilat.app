use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::lock;
use crate::domain::ai_cost::{AiCost, AiCostRepository};
use crate::domain::customer::{
    CustomerPlan, CustomerRepository, MonthWork, NewAccount, OwnTeam, TimeSpan,
};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryCustomerRepository {
    pub accounts: Mutex<Vec<NewAccount>>,
    pub plans: Mutex<Vec<CustomerPlan>>,
    pub costs: Mutex<Vec<AiCost>>,
    pub posts: Mutex<i64>,
}

#[async_trait]
impl AiCostRepository for MemoryCustomerRepository {
    async fn save_cost(&self, cost: &AiCost) -> Result<()> {
        lock(&self.costs).push(*cost);
        Ok(())
    }
}

#[async_trait]
impl CustomerRepository for MemoryCustomerRepository {
    async fn find_first_account(&self, _: &OwnTeam) -> Result<Option<DateTime<Utc>>> {
        let accounts = lock(&self.accounts);
        Ok(accounts.iter().map(|account| account.created_at).min())
    }

    async fn list_new_accounts(
        &self,
        _: &OwnTeam,
        (from, to): TimeSpan,
    ) -> Result<Vec<NewAccount>> {
        let accounts = lock(&self.accounts).clone().into_iter();
        let is_new = |account: &NewAccount| account.created_at >= from && account.created_at < to;
        Ok(accounts.filter(is_new).collect())
    }

    async fn list_customer_plans(&self, _: &OwnTeam) -> Result<Vec<CustomerPlan>> {
        Ok(lock(&self.plans).clone())
    }

    async fn load_month_work(&self, _: &OwnTeam, _: TimeSpan) -> Result<MonthWork> {
        let costs = lock(&self.costs);
        let dollars = costs.iter().map(|cost| cost.dollars).sum();
        Ok(MonthWork {
            posts: *lock(&self.posts),
            ai_dollars: (!costs.is_empty()).then_some(dollars),
        })
    }
}
