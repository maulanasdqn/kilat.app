use chrono::Utc;
use uuid::Uuid;

use super::billing_service::BillingService;
use crate::domain::billing::BillingStatus;
use crate::domain::error::DomainError;
use crate::domain::plan_end::{EndReason, PlanEnd};
use crate::domain::port::Result;

const OLD_PAGE: &str = "Your payment changed a moment ago. Read this page again before you cancel.";

impl BillingService {
    pub async fn set_ending(&self, workspace_id: Uuid, is_ending: bool) -> Result<()> {
        let known = self.get_open(workspace_id).await?;
        let id = &known.subscription_id;
        let fresh = self.provider.load_subscription(id).await?;
        let is_stopped = fresh.is_late() || fresh.status == BillingStatus::Ended;
        let changed = if is_ending && known.is_late() && is_stopped {
            self.provider.stop_late_plan(&fresh).await?
        } else if fresh.status == known.status {
            self.provider.set_ending(&fresh, is_ending).await?
        } else {
            self.save_paid(workspace_id, &fresh).await?;
            return Err(DomainError::AlreadyExists(OLD_PAGE.to_string()));
        };
        self.save_state(workspace_id, (&changed, Utc::now())).await
    }

    pub async fn stop_plan(&self, workspace_id: Uuid, reason: Option<EndReason>) -> Result<()> {
        let plan = self.get_open(workspace_id).await?.plan;
        self.set_ending(workspace_id, true).await?;
        let Some(reason) = reason else {
            return Ok(());
        };
        let end = PlanEnd {
            workspace_id,
            plan,
            reason,
            chosen_at: Utc::now(),
        };
        if let Err(error) = self.subscriptions.save_plan_end(&end).await {
            tracing::warn!(%error, "The reason for the end of a plan was not saved.");
        }
        Ok(())
    }
}
