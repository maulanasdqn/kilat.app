use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::account_service::AccountService;
use super::billing_service::BillingService;
use super::left_account_mail::build_left_mail;
use crate::domain::account::Person;
use crate::domain::billing::Subscription;
use crate::domain::left_account::{LeavingAccount, LeftAccount};
use crate::domain::port::Result;
use crate::domain::removed_brand::format_last_day;
use crate::infrastructure::secret_token::build_token_hash;

impl AccountService {
    pub(super) async fn find_known(&self, email: &str) -> Result<Option<Person>> {
        let found = self.ports.accounts.find_person(email).await?;
        Ok(found.filter(|person| !person.is_gone(Utc::now())))
    }

    pub async fn load_leaving(&self, person_id: Uuid) -> Result<LeavingAccount> {
        self.ports.accounts.load_leaving(person_id).await
    }

    pub async fn hide_account(&self, person: &Person, now: DateTime<Utc>) -> Result<()> {
        let has_brand = !self.load_leaving(person.id).await?.brand_ids.is_empty();
        if !self.ports.accounts.hide_account(person.id, now).await? {
            return Ok(());
        }
        let link = self.build_page_link("/log-in");
        let mail = build_left_mail(&person.email, (&format_last_day(now), &link), has_brand);
        if let Err(error) = self.send_mail(&mail).await {
            tracing::warn!(%error, "Did not send the email about a deleted account.");
        }
        Ok(())
    }

    pub async fn find_left(&self, token: &str) -> Result<Option<LeftAccount>> {
        let hash = build_token_hash(token);
        self.ports.accounts.find_left(&hash, Utc::now()).await
    }

    pub async fn restore_account(&self, person_id: Uuid) -> Result<bool> {
        let accounts = &self.ports.accounts;
        accounts.restore_account(person_id, Utc::now()).await
    }
}

impl BillingService {
    pub async fn stop_all_plans(&self, workspace_id: Uuid) -> Result<()> {
        let Some(customer_id) = self.subscriptions.find_customer(workspace_id).await? else {
            return Ok(());
        };
        self.provider.close_checkouts(&customer_id).await?;
        let rows = self.provider.list_subscriptions(&customer_id).await?;
        for row in rows.iter().filter(|row| Subscription::is_open(row)) {
            let stopped = self.provider.stop_late_plan(row).await?;
            self.save_state(workspace_id, (&stopped, Utc::now()))
                .await?;
        }
        Ok(())
    }
}
