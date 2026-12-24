use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;

use super::forms::WORKSPACE_KEY;
use super::provider::StripePrices;
use crate::domain::billing::{BillingEvent, BillingStatus, Invoice, Payment, Subscription};

const CHANGE_EVENT: &str = "customer.subscription.";
const PAID_EVENT: &str = "invoice.paid";

#[derive(Deserialize)]
pub struct IdRow {
    pub id: String,
}

#[derive(Deserialize)]
struct Moments {
    #[serde(with = "chrono::serde::ts_seconds")]
    start: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    end: DateTime<Utc>,
}

#[derive(Deserialize)]
struct ItemRow {
    id: String,
    price: IdRow,
    #[serde(with = "chrono::serde::ts_seconds")]
    current_period_start: DateTime<Utc>,
    #[serde(with = "chrono::serde::ts_seconds")]
    current_period_end: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct Rows<T> {
    pub data: Vec<T>,
}

#[derive(Deserialize)]
pub struct SubscriptionRow {
    id: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    created: DateTime<Utc>,
    customer: String,
    status: String,
    cancel_at_period_end: bool,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    trial_end: Option<DateTime<Utc>>,
    #[serde(default)]
    metadata: HashMap<String, String>,
    #[serde(default)]
    default_payment_method: Value,
    items: Rows<ItemRow>,
}

#[derive(Deserialize)]
pub struct InvoiceRow {
    number: Option<String>,
    #[serde(with = "chrono::serde::ts_seconds")]
    created: DateTime<Utc>,
    total: i64,
    currency: String,
    status: Option<String>,
    hosted_invoice_url: Option<String>,
}

#[derive(Deserialize)]
struct LineRow {
    amount: i64,
    period: Moments,
    #[serde(default)]
    pricing: Value,
}

#[derive(Deserialize)]
pub struct PreviewRow {
    pub amount_due: i64,
    lines: Rows<LineRow>,
}

#[derive(Deserialize)]
struct PaidRow {
    parent: Value,
    lines: Rows<LineRow>,
}

#[derive(Deserialize)]
struct EventData {
    object: Value,
}

#[derive(Deserialize)]
struct EventRow {
    r#type: String,
    data: EventData,
}

fn read_status(status: &str) -> BillingStatus {
    match status {
        "active" | "trialing" => BillingStatus::Active,
        "past_due" | "unpaid" => BillingStatus::PastDue,
        "canceled" | "incomplete_expired" => BillingStatus::Ended,
        _ => BillingStatus::Incomplete,
    }
}

impl SubscriptionRow {
    pub fn build_subscription(self, prices: &StripePrices) -> Option<Subscription> {
        let item = self.items.data.into_iter().next()?;
        let card = &self.default_payment_method["card"]["last4"];
        let workspace_id = self.metadata.get(WORKSPACE_KEY);
        Some(Subscription {
            created_at: self.created,
            customer_id: self.customer,
            subscription_id: self.id,
            item_id: item.id,
            plan: prices.find_plan(&item.price.id)?,
            status: read_status(&self.status),
            starts_at: item.current_period_start,
            ends_at: item.current_period_end,
            is_ending: self.cancel_at_period_end,
            trial_ends_at: self.trial_end,
            workspace_id: workspace_id.and_then(|id| id.parse().ok()),
            card_end: card.as_str().map(str::to_string),
        })
    }
}

impl InvoiceRow {
    pub fn is_real(&self) -> bool {
        matches!(
            self.status.as_deref(),
            Some("open" | "paid" | "uncollectible")
        )
    }

    pub fn build_invoice(self) -> Invoice {
        Invoice {
            number: self.number,
            created_at: self.created,
            cents: self.total,
            currency: self.currency,
            is_paid: self.status.as_deref() == Some("paid"),
            url: self.hosted_invoice_url,
        }
    }
}

impl PreviewRow {
    pub fn find_end(&self) -> Option<DateTime<Utc>> {
        self.lines.data.iter().map(|line| line.period.end).max()
    }
}

impl PaidRow {
    fn build_payment(self, prices: &StripePrices) -> Option<Payment> {
        let id = &self.parent["subscription_details"]["subscription"];
        let subscription_id = id.as_str()?.to_string();
        let paid = self.lines.data.into_iter().filter(|line| line.amount > 0);
        let payments = paid.filter_map(|line| {
            let price = line.pricing["price_details"]["price"].as_str()?;
            Some(Payment {
                subscription_id: subscription_id.clone(),
                plan: prices.find_plan(price)?,
                starts_at: line.period.start,
                ends_at: line.period.end,
            })
        });
        payments.max_by_key(|payment| payment.ends_at)
    }
}

pub fn read_event_row(body: &str, prices: &StripePrices) -> Option<BillingEvent> {
    let event = serde_json::from_str::<EventRow>(body).ok()?;
    let object = event.data.object;
    if event.r#type.starts_with(CHANGE_EVENT) {
        let id = object["id"].as_str()?;
        return Some(BillingEvent::Changed(id.to_string()));
    }
    if event.r#type != PAID_EVENT {
        return Some(BillingEvent::Other);
    }
    let paid = serde_json::from_value::<PaidRow>(object).ok();
    let payment = paid.and_then(|row| row.build_payment(prices));
    Some(payment.map_or(BillingEvent::Other, BillingEvent::Paid))
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
