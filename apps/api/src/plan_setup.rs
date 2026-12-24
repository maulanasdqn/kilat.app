use std::sync::Arc;

use anyhow::{ensure, Context, Result};
use kilat_api::http::marketing::credits::CreditSetup;
use kilat_core::adapter::surreal::{SurrealCreditRepository, SurrealStore};
use kilat_core::domain::credit::CreditRules;

use crate::get_env_or;

fn read_count(name: &str, start: &str) -> Result<i64> {
    let count = get_env_or(name, start).parse::<i64>();
    let count = count.with_context(|| format!("{name} must be a number"))?;
    ensure!(count > 0, "{name} must be more than 0");
    Ok(count)
}

pub fn build_credit_setup(store: &SurrealStore) -> Result<Option<CreditSetup>> {
    let is_open: bool = get_env_or("PLANS_OPEN", "false")
        .parse()
        .context("PLANS_OPEN must be true or false")?;
    let rules = CreditRules {
        post: read_count("CREDITS_PER_POST", "74")?,
        video: read_count("CREDITS_PER_VIDEO", "297")?,
        trial_days: read_count("TRIAL_DAYS", "14")?,
        trial_credits: read_count("TRIAL_CREDITS", "500")?,
    };
    Ok(is_open.then(|| CreditSetup {
        repository: Arc::new(SurrealCreditRepository::new(store.clone())),
        rules,
    }))
}
