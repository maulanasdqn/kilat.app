use uuid::Uuid;

use super::billing_service::BillingService;
use crate::domain::billing::Subscription;
use crate::domain::late_bill::{LateBill, LatePlan};
use crate::domain::port::Result;

impl BillingService {
    async fn find_late_plan(&self, row: Subscription) -> Result<Option<LatePlan>> {
        let Some(workspace_id) = row.workspace_id else {
            return Ok(None);
        };
        let period = self.credits.find_period(workspace_id).await?;
        Ok(period.map(|period| LatePlan {
            workspace_id,
            subscription: row,
            stops_at: period.open_until.unwrap_or(period.ends_at),
        }))
    }

    pub async fn list_late_plans(&self) -> Result<Vec<LatePlan>> {
        let mut plans = Vec::new();
        for row in self.subscriptions.list_late().await? {
            plans.extend(self.find_late_plan(row).await?);
        }
        Ok(plans)
    }

    pub async fn load_late_bill(&self, workspace_id: Uuid) -> Result<Option<(LatePlan, LateBill)>> {
        let open = self.load_open(workspace_id).await?;
        let Some(late) = open.filter(Subscription::is_late) else {
            return Ok(None);
        };
        let bill = self.provider.find_late_bill(&late).await?;
        let workspace_id = Some(workspace_id);
        let plan = self.find_late_plan(Subscription {
            workspace_id,
            ..late
        });
        Ok(plan.await?.zip(bill))
    }

    pub async fn pay_late_bill(&self, workspace_id: Uuid) -> Result<()> {
        let current = self.get_open(workspace_id).await?;
        let paid = match self.provider.find_late_bill(&current).await? {
            Some(bill) => self.provider.pay_late_bill(&bill.id).await,
            None => Ok(()),
        };
        let id = &current.subscription_id;
        let fresh = self.provider.load_subscription(id).await?;
        if fresh.is_late() {
            paid?;
        }
        self.save_paid(workspace_id, &fresh).await
    }

    pub async fn save_new_card(&self, workspace_id: Uuid) -> Result<()> {
        let current = self.get_open(workspace_id).await?;
        let changed = self.provider.save_new_card(&current).await?;
        let is_late = changed.is_late();
        let read_at = chrono::Utc::now();
        self.save_state(workspace_id, (&changed, read_at)).await?;
        if is_late {
            return self.pay_late_bill(workspace_id).await;
        }
        Ok(())
    }
}
