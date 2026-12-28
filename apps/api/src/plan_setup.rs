use std::sync::Arc;

use anyhow::{bail, ensure, Context, Result};
use kilat_api::http::marketing::credits::CreditSetup;
use kilat_core::adapter::fake_payment::FakePayments;
use kilat_core::adapter::stripe::{StripeConfig, StripePrices, StripeProvider, STRIPE_URL};
use kilat_core::adapter::surreal::{
    SurrealAccountRepository, SurrealBillingRepository, SurrealCreditRepository, SurrealStore,
};
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::billing::PaymentProvider;
use kilat_core::domain::credit::{CreditRules, PlanKind};
use kilat_core::domain::plan_offer::{PlanOffer, PriceList};

use crate::account_setup::DEFAULT_SITE_URL;
use crate::get_env_or;

const CURRENCY: &str = "usd";
const TEST_KEYS: [&str; 2] = ["sk_test_", "rk_test_"];

const ARTICLE_PRICE: &str = "CREDITS_PER_ARTICLE";
const EMAIL_PRICE: &str = "CREDITS_PER_EMAIL";

fn read_count(name: &str, start: &str) -> Result<i64> {
    let count = get_env_or(name, start).parse::<i64>();
    let count = count.with_context(|| format!("{name} must be a number"))?;
    ensure!(count > 0, "{name} must be more than 0");
    Ok(count)
}

fn find_price(name: &str) -> Result<Option<i64>> {
    if get_env_or(name, "").trim().is_empty() {
        return Ok(None);
    }
    read_count(name, "").map(Some)
}

pub fn find_article_price() -> Result<Option<i64>> {
    find_price(ARTICLE_PRICE)
}

pub fn find_email_price() -> Result<Option<i64>> {
    find_price(EMAIL_PRICE)
}

fn read_switch(name: &str, start: &str) -> Result<bool> {
    let switch = get_env_or(name, start).parse();
    switch.with_context(|| format!("{name} must be true or false"))
}

fn read_text(name: &str) -> Result<String> {
    let text = get_env_or(name, "");
    ensure!(!text.is_empty(), "PAYMENTS=stripe needs {name}");
    Ok(text)
}

fn read_offer((plan, name): (PlanKind, &str), start: [&str; 6]) -> Result<PlanOffer> {
    let read = |part: &str, start| read_count(&format!("{name}_{part}"), start);
    Ok(PlanOffer {
        plan,
        cents: read("CENTS", start[0])?,
        credits: read("CREDITS", start[1])?,
        shops: read("SHOPS", start[2])?,
        channels: read("CHANNELS", start[3])?,
        people: read("PEOPLE", start[4])?,
        brands: read("BRANDS", start[5])?,
    })
}

fn read_prices() -> Result<PriceList> {
    let starter = (PlanKind::Starter, "STARTER");
    Ok(PriceList {
        currency: CURRENCY.to_string(),
        offers: vec![
            read_offer(starter, ["4900", "2000", "5", "5", "3", "1"])?,
            read_offer(
                (PlanKind::Pro, "PRO"),
                ["9900", "5000", "20", "8", "10", "1"],
            )?,
        ],
    })
}

fn build_stripe() -> Result<StripeProvider> {
    let key = read_text("STRIPE_KEY")?;
    let is_test = TEST_KEYS.iter().any(|start| key.starts_with(start));
    ensure!(
        is_test || read_switch("PAYMENTS_LIVE", "false")?,
        "STRIPE_KEY is a live key. Use a test key, or set PAYMENTS_LIVE=true"
    );
    let provider = StripeProvider::new(StripeConfig {
        url: get_env_or("STRIPE_URL", STRIPE_URL),
        key,
        hook_secret: read_text("STRIPE_HOOK_SECRET")?,
        prices: StripePrices {
            starter: read_text("STRIPE_PRICE_STARTER")?,
            pro: read_text("STRIPE_PRICE_PRO")?,
        },
        has_tax: read_switch("STRIPE_TAX", "false")?,
    });
    Ok(provider?)
}

fn build_billing(store: &SurrealStore) -> Result<Option<Arc<BillingService>>> {
    let prices = read_prices()?;
    let provider: Arc<dyn PaymentProvider> = match get_env_or("PAYMENTS", "closed").as_str() {
        "closed" => return Ok(None),
        "fake" => Arc::new(FakePayments::new(prices.clone())),
        "stripe" => Arc::new(build_stripe()?),
        _ => bail!("PAYMENTS must be closed, fake or stripe"),
    };
    Ok(Some(Arc::new(BillingService {
        provider,
        subscriptions: Arc::new(SurrealBillingRepository::new(store.clone())),
        credits: Arc::new(SurrealCreditRepository::new(store.clone())),
        waits: Arc::new(SurrealAccountRepository::new(store.clone())),
        prices,
        late_days: read_count("LATE_DAYS", "7")?,
    })))
}

pub fn build_credit_setup(store: &SurrealStore) -> Result<Option<CreditSetup>> {
    if !read_switch("PLANS_OPEN", "false")? {
        return Ok(None);
    }
    Ok(Some(CreditSetup {
        repository: Arc::new(SurrealCreditRepository::new(store.clone())),
        asks: Arc::new(SurrealCreditRepository::new(store.clone())),
        rules: CreditRules {
            post: read_count("CREDITS_PER_POST", "74")?,
            video: read_count("CREDITS_PER_VIDEO", "297")?,
            carousel: read_count("CREDITS_PER_CAROUSEL", "74")?,
            article: find_article_price()?.unwrap_or_default(),
            email: find_email_price()?.unwrap_or_default(),
            look: read_count("CREDITS_PER_LOOK", "12")?,
            trial_days: read_count("TRIAL_DAYS", "14")?,
            trial_credits: read_count("TRIAL_CREDITS", "500")?,
        },
        billing: build_billing(store)?,
        site_url: get_env_or("SITE_URL", DEFAULT_SITE_URL),
        trial_shops: read_count("TRIAL_SHOPS", "5")?,
        has_ads_after: read_switch("ADS_AFTER_PLAN", "true")?,
    }))
}
