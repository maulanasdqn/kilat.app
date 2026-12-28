use std::sync::Arc;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use kilat_api::http::marketing::credits::CreditSetup;
use kilat_api::http::marketing::MarketingState;
use kilat_core::adapter::fake_payment::FakePayments;
use kilat_core::adapter::memory::{
    MemoryAccountRepository, MemoryAskRepository, MemoryBillingRepository, MemoryCreditRepository,
};
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::credit::{CreditRules, PlanKind};
use kilat_core::domain::plan_offer::{PlanOffer, PriceList};
use serde_json::Value;

use super::build_marketing_state;
use super::post_world::PostWorld;

pub const EMAIL: &str = "first@example.com";
pub const PLAN: &str = "/credits";

pub fn build_prices() -> PriceList {
    let build = |plan, cents, credits, (shops, brands)| PlanOffer {
        plan,
        cents,
        credits,
        shops,
        channels: 5,
        people: 3,
        brands,
    };
    PriceList {
        currency: "usd".to_string(),
        offers: vec![
            build(PlanKind::Starter, 4_900, 2_000, (5, 1)),
            build(PlanKind::Pro, 9_900, 5_000, (20, 3)),
        ],
    }
}

fn build_rules(trial_credits: i64) -> CreditRules {
    CreditRules {
        post: 74,
        video: 297,
        carousel: 74,
        article: 148,
        email: 12,
        look: 12,
        trial_days: 14,
        trial_credits,
    }
}

pub struct CreditWorld {
    pub posts: PostWorld,
    pub payments: Arc<FakePayments>,
    pub credits: Arc<MemoryCreditRepository>,
    pub billing: Arc<BillingService>,
}

impl CreditWorld {
    pub async fn build(trial_credits: i64) -> Self {
        Self::build_with(trial_credits, true).await
    }

    pub async fn build_with(trial_credits: i64, has_ads_after: bool) -> Self {
        let marketing = build_marketing_state();
        Self::build_from(marketing, (trial_credits, has_ads_after)).await
    }

    pub async fn build_from(
        mut marketing: MarketingState,
        (trial_credits, has_ads_after): (i64, bool),
    ) -> Self {
        let credits = Arc::new(MemoryCreditRepository::default());
        let people = Arc::new(MemoryAccountRepository::default());
        let prices = build_prices();
        let payments = Arc::new(FakePayments::new(prices.clone()));
        let billing = Arc::new(BillingService {
            provider: payments.clone(),
            subscriptions: Arc::new(MemoryBillingRepository::default()),
            credits: credits.clone(),
            waits: people.clone(),
            prices,
            late_days: 7,
        });
        marketing.posts.monthly_total = 40;
        marketing.posts.monthly_posts = 20;
        marketing.credits = Some(CreditSetup {
            repository: credits.clone(),
            asks: Arc::new(MemoryAskRepository::default()),
            rules: build_rules(trial_credits),
            billing: Some(billing.clone()),
            site_url: "https://kilat.test/".to_string(),
            trial_shops: 5,
            has_ads_after,
        });
        let posts = PostWorld::build_with_people(marketing, (Arc::default(), people)).await;
        Self {
            posts,
            payments,
            credits,
            billing,
        }
    }

    pub async fn accept_email(&self) {
        let (accounts, cookie) = (&self.posts.accounts, &self.posts.cookie);
        accounts.accept_email_link(EMAIL, cookie).await;
    }

    pub async fn load(&self, path: &str) -> Value {
        let answer = self.posts.send((Method::GET, path), Value::Null).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
        answer.json
    }

    pub async fn wait_for_credits(&self, left: i64) -> Value {
        for _ in 0..200 {
            let plan = self.load(PLAN).await;
            if plan["credits_left"] == left {
                return plan;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("The credits did not reach {left}.");
    }

    pub fn find_workspace(&self) -> uuid::Uuid {
        let periods = self.credits.periods.lock().unwrap();
        let mut owners = periods.keys().copied();
        owners.next().unwrap_or_default()
    }

    pub fn end_period(&self) {
        let mut periods = self.credits.periods.lock().unwrap();
        for period in periods.values_mut() {
            period.starts_at -= chrono::Duration::days(15);
            period.ends_at -= chrono::Duration::days(15);
        }
    }
}
