use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use chrono::{DateTime, Months, SubsecRound, Utc};
use uuid::Uuid;

use crate::domain::billing::{
    BillingEvent, BillingPage, BillingStatus, ChangePrice, Checkout, CheckoutRequest, Invoice,
    PageLinks, PaymentProvider, Subscription,
};
use crate::domain::credit::PlanKind;
use crate::domain::error::DomainError;
use crate::domain::plan_offer::PriceList;
use crate::domain::port::Result;

const CARD_END: &str = "4242";

pub struct FakePayments {
    prices: PriceList,
    rows: Mutex<HashMap<String, Subscription>>,
    pub bill_emails: Mutex<HashMap<String, String>>,
    pub is_card_refused: Mutex<bool>,
    pub is_silent: Mutex<bool>,
}

pub(super) fn add_month(day: DateTime<Utc>) -> DateTime<Utc> {
    day.checked_add_months(Months::new(1)).unwrap_or(day)
}

pub(super) fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

impl FakePayments {
    pub fn new(prices: PriceList) -> Self {
        Self {
            prices,
            rows: Mutex::default(),
            bill_emails: Mutex::default(),
            is_card_refused: Mutex::new(false),
            is_silent: Mutex::new(false),
        }
    }

    pub(super) fn get_cents(&self, plan: PlanKind) -> i64 {
        self.prices.get_offer(plan).map_or(0, |offer| offer.cents)
    }

    pub(super) fn list_rows(&self, customer_id: &str) -> Vec<Subscription> {
        let rows = lock(&self.rows);
        let own = rows.values().filter(|row| row.customer_id == customer_id);
        own.cloned().collect()
    }

    pub fn save(&self, row: Subscription) -> Subscription {
        lock(&self.rows).insert(row.subscription_id.clone(), row.clone());
        row
    }
}

#[async_trait]
impl PaymentProvider for FakePayments {
    async fn start_checkout(&self, request: &CheckoutRequest) -> Result<Checkout> {
        let now = Utc::now().trunc_subsecs(0);
        let trial_ends_at = request.trial_ends_at.filter(|ends_at| *ends_at > now);
        let id = Uuid::new_v4();
        let customer_id = request.customer_id.clone();
        let opened = self.save(Subscription {
            created_at: now,
            customer_id: customer_id.unwrap_or_else(|| format!("cus_{id}")),
            subscription_id: format!("sub_{id}"),
            item_id: format!("si_{id}"),
            plan: request.plan,
            status: BillingStatus::Active,
            starts_at: now,
            ends_at: trial_ends_at.unwrap_or_else(|| add_month(now)),
            is_ending: false,
            trial_ends_at,
            workspace_id: Some(request.workspace_id),
            card_end: Some(CARD_END.to_string()),
        });
        Ok(Checkout {
            url: request.done_url.clone(),
            opened: Some(opened),
        })
    }

    async fn load_subscription(&self, id: &str) -> Result<Subscription> {
        let found = lock(&self.rows).get(id).cloned();
        found.ok_or_else(|| DomainError::NotFound("This plan is not here.".to_string()))
    }

    async fn load_change_price(
        &self,
        current: &Subscription,
        (plan, at): (PlanKind, DateTime<Utc>),
    ) -> Result<ChangePrice> {
        let left = (current.ends_at - at).num_seconds().max(0);
        let month = (current.ends_at - current.starts_at).num_seconds().max(1);
        let unused = if current.is_in_trial() {
            0
        } else {
            self.get_cents(current.plan) * left / month
        };
        Ok(ChangePrice {
            cents: (self.get_cents(plan) - unused).max(0),
            ends_at: add_month(at),
        })
    }

    async fn start_plan_now(
        &self,
        current: &Subscription,
        (plan, at): (PlanKind, DateTime<Utc>),
    ) -> Result<Subscription> {
        if *lock(&self.is_card_refused) {
            return Err(DomainError::QuotaExceeded(
                "Your bank refused the card.".to_string(),
            ));
        }
        Ok(self.save(Subscription {
            plan,
            starts_at: at,
            ends_at: add_month(at),
            is_ending: false,
            trial_ends_at: current.trial_ends_at.map(|ends_at| ends_at.min(at)),
            ..current.clone()
        }))
    }

    async fn set_next_plan(&self, current: &Subscription, plan: PlanKind) -> Result<Subscription> {
        let current = current.clone();
        let is_ending = false;
        Ok(self.save(Subscription {
            plan,
            is_ending,
            ..current
        }))
    }

    async fn set_ending(&self, current: &Subscription, is_ending: bool) -> Result<Subscription> {
        let current = current.clone();
        Ok(self.save(Subscription {
            is_ending,
            ..current
        }))
    }

    async fn list_invoices(&self, customer_id: &str) -> Result<Vec<Invoice>> {
        let rows = self.list_rows(customer_id);
        let paid = rows.iter().filter_map(Subscription::build_payment);
        let invoices = paid.map(|payment| Invoice {
            number: Some("KILAT-0001".to_string()),
            created_at: payment.starts_at,
            cents: self.get_cents(payment.plan),
            currency: self.prices.currency.clone(),
            is_paid: true,
            url: None,
        });
        Ok(invoices.collect())
    }

    async fn open_page(
        &self,
        _id: &str,
        (page, links): (BillingPage, PageLinks<'_>),
    ) -> Result<String> {
        let url = match page {
            BillingPage::Card => links.done_url,
            BillingPage::Company => links.back_url,
        };
        Ok(url.to_string())
    }

    fn read_event(&self, _body: &str, _signature: &str) -> Result<BillingEvent> {
        Err(DomainError::Unauthorized)
    }
}
