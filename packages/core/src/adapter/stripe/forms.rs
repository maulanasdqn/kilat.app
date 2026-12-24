use chrono::{DateTime, Duration, Utc};

use super::client::Form;
use crate::domain::billing::{BillingPage, CheckoutRequest, PageLinks, Subscription};

pub const WORKSPACE_KEY: &str = "kilat_workspace_id";
pub const CARD_FIELD: &str = "default_payment_method";
const DAY_SECS: i64 = 86_400;

pub fn build_form<const N: usize>(pairs: [(&str, &str); N]) -> Form {
    let pairs = pairs.into_iter();
    pairs
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

fn list_trial_fields(ends_at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Form {
    let left = ends_at.map_or(Duration::zero(), |ends_at| ends_at - now);
    if left <= Duration::zero() {
        return Form::new();
    }
    if left >= Duration::hours(48) + Duration::minutes(10) {
        let end = (now + left).timestamp().to_string();
        return build_form([("subscription_data[trial_end]", &end)]);
    }
    let days = (left.num_seconds() + DAY_SECS) / DAY_SECS;
    build_form([("subscription_data[trial_period_days]", &days.to_string())])
}

pub fn build_checkout_form(
    request: &CheckoutRequest,
    (price, has_tax): (&str, bool),
    now: DateTime<Utc>,
) -> Form {
    let workspace = request.workspace_id.to_string();
    let mut form = build_form([
        ("mode", "subscription"),
        ("payment_method_types[0]", "card"),
        ("line_items[0][price]", price),
        ("line_items[0][quantity]", "1"),
        ("success_url", &request.done_url),
        ("cancel_url", &request.back_url),
        ("client_reference_id", &workspace),
        ("tax_id_collection[enabled]", "true"),
        ("automatic_tax[enabled]", &has_tax.to_string()),
    ]);
    let workspace_field = format!("subscription_data[metadata][{WORKSPACE_KEY}]");
    form.push((workspace_field, workspace));
    form.extend(list_trial_fields(request.trial_ends_at, now));
    form.extend(match &request.customer_id {
        Some(id) => build_form([
            ("customer", id),
            ("customer_update[name]", "auto"),
            ("customer_update[address]", "auto"),
        ]),
        None => build_form([("customer_email", &request.email)]),
    });
    form
}

fn list_start_fields(current: &Subscription, at: DateTime<Utc>) -> Vec<(&'static str, String)> {
    if current.is_in_trial() {
        return vec![("trial_end", "now".to_string())];
    }
    vec![
        ("billing_cycle_anchor", "now".to_string()),
        ("proration_date", at.timestamp().to_string()),
    ]
}

pub fn build_preview_form(current: &Subscription, (price, at): (&str, DateTime<Utc>)) -> Form {
    let mut form = build_form([
        ("subscription", &current.subscription_id),
        ("subscription_details[items][0][id]", &current.item_id),
        ("subscription_details[items][0][price]", price),
        ("subscription_details[proration_behavior]", "always_invoice"),
    ]);
    let fields = list_start_fields(current, at).into_iter();
    form.extend(fields.map(|(name, value)| (format!("subscription_details[{name}]"), value)));
    form
}

pub fn build_upgrade_form(current: &Subscription, (price, at): (&str, DateTime<Utc>)) -> Form {
    let mut form = build_form([
        ("items[0][id]", &current.item_id),
        ("items[0][price]", price),
        ("proration_behavior", "always_invoice"),
        ("payment_behavior", "error_if_incomplete"),
        ("cancel_at_period_end", "false"),
        ("expand[0]", CARD_FIELD),
    ]);
    let fields = list_start_fields(current, at).into_iter();
    form.extend(fields.map(|(name, value)| (name.to_string(), value)));
    form
}

pub fn build_next_form(current: &Subscription, price: &str) -> Form {
    build_form([
        ("items[0][id]", &current.item_id),
        ("items[0][price]", price),
        ("proration_behavior", "none"),
        ("cancel_at_period_end", "false"),
        ("expand[0]", CARD_FIELD),
    ])
}

pub fn build_ending_form(is_ending: bool) -> Form {
    build_form([
        ("cancel_at_period_end", &is_ending.to_string()),
        ("expand[0]", CARD_FIELD),
    ])
}

pub fn build_page_form(customer_id: &str, (page, links): (BillingPage, PageLinks<'_>)) -> Form {
    let mut form = build_form([("customer", customer_id), ("return_url", links.back_url)]);
    if page == BillingPage::Card {
        let done = "flow_data[after_completion]";
        form.extend(build_form([
            ("flow_data[type]", "payment_method_update"),
            (&format!("{done}[type]"), "redirect"),
            (&format!("{done}[redirect][return_url]"), links.done_url),
        ]));
    }
    form
}

#[cfg(test)]
#[path = "forms_tests.rs"]
mod tests;
