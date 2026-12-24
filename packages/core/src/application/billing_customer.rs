use uuid::Uuid;

use super::billing_service::BillingService;
use crate::domain::billing::{CheckoutRequest, Subscription};
use crate::domain::port::Result;

impl BillingService {
    async fn load_customer(&self, request: &CheckoutRequest) -> Result<String> {
        let workspace_id = request.workspace_id;
        if let Some(known) = self.subscriptions.find_customer(workspace_id).await? {
            return Ok(known);
        }
        let old = self.subscriptions.find_subscription(workspace_id).await?;
        let created = if let Some(row) = old {
            row.customer_id
        } else {
            let created = self.provider.create_customer(workspace_id, &request.email);
            created.await?
        };
        self.subscriptions
            .save_customer(workspace_id, &created)
            .await?;
        let saved = self.subscriptions.find_customer(workspace_id).await?;
        Ok(saved.unwrap_or(created))
    }

    pub(super) async fn load_first_plan(&self, customer_id: &str) -> Result<Option<Subscription>> {
        let mut rows = self.provider.list_subscriptions(customer_id).await?;
        rows.retain(Subscription::is_open);
        rows.sort_by_key(|row| row.created_at);
        let mut rows = rows.into_iter();
        let first = rows.next();
        for extra in rows {
            let id = extra.subscription_id;
            tracing::error!(%id, "A workspace paid two times. kilat stops this plan and refunds it.");
            self.provider.stop_extra_plan(&id).await?;
        }
        Ok(first)
    }

    pub async fn load_new_plan(&self, workspace_id: Uuid) -> Result<()> {
        if self.load_open(workspace_id).await?.is_some() {
            return Ok(());
        }
        let customer_id = self.subscriptions.find_customer(workspace_id).await?;
        let Some(customer_id) = customer_id else {
            return Ok(());
        };
        match self.load_first_plan(&customer_id).await? {
            Some(found) => self.save_paid(workspace_id, &found).await,
            None => Ok(()),
        }
    }

    pub(super) async fn load_free_customer(
        &self,
        request: &CheckoutRequest,
    ) -> Result<Option<String>> {
        let customer_id = self.load_customer(request).await?;
        if let Some(found) = self.load_first_plan(&customer_id).await? {
            self.save_paid(request.workspace_id, &found).await?;
            return Ok(None);
        }
        self.provider.close_checkouts(&customer_id).await?;
        Ok(Some(customer_id))
    }
}
