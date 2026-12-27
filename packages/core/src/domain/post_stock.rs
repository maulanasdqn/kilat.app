use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;
use super::port::Result as PortResult;
use super::post::{Post, PostProduct, PostState};
use super::post_plan::OwnedPost;
use super::post_price::{build_price_post, ProductRead};

const FRESH_MINUTES: i64 = 10;
const CLOSED_STOP: &str = "This post does not wait for a product. Load the page again.";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StockStep {
    #[default]
    Open,
    Wait,
    Anyway,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StockChoice {
    Wait,
    Anyway,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct StockStop {
    pub step: StockStep,
    pub looked_at: DateTime<Utc>,
    pub person_id: Option<Uuid>,
}

#[async_trait]
pub trait StockRepository: Send + Sync {
    async fn take_stock_looks(
        &self,
        limits: (DateTime<Utc>, DateTime<Utc>),
    ) -> PortResult<Vec<OwnedPost>>;
}

fn is_sold_out(read: &ProductRead) -> bool {
    matches!(read, ProductRead::Found { stock, .. } if stock.is_sold_out)
}

impl Post {
    fn find_stock_step(&self) -> Option<StockStep> {
        self.stock_stop.as_ref().map(|stop| stop.step)
    }

    pub fn is_look_due(&self, before: DateTime<Utc>) -> bool {
        let is_open = self.is_stock_stopped() || self.is_stock_waiting();
        let mut stops = self.stock_stop.iter();
        is_open && stops.any(|stop| stop.looked_at <= before)
    }

    pub fn is_stock_stopped(&self) -> bool {
        self.plan.is_some() && self.find_stock_step() == Some(StockStep::Open)
    }

    pub fn is_stock_waiting(&self) -> bool {
        self.find_stock_step() == Some(StockStep::Wait)
    }

    pub fn is_stock_back(&self) -> bool {
        self.plan.is_none() && self.find_stock_step() == Some(StockStep::Back)
    }

    pub fn is_stopped(&self) -> bool {
        self.has_open_claim() || self.is_stock_stopped()
    }

    pub fn is_stock_old(&self, now: DateTime<Utc>) -> bool {
        let product = &self.product;
        let limit = now - Duration::minutes(FRESH_MINUTES);
        let is_fresh = product.price_read_at.is_some_and(|read_at| read_at > limit);
        let is_decided = self.find_stock_step() == Some(StockStep::Anyway);
        let is_open = self.state == PostState::Ready && product.link.is_some() && !is_decided;
        is_open && (product.stock.is_sold_out || !is_fresh)
    }

    fn build_step(self, step: StockStep, now: DateTime<Utc>) -> Self {
        let old = self.stock_stop.clone().unwrap_or_default();
        let planned_by = self.plan.as_ref().and_then(|plan| plan.planned_by);
        let stock_stop = Some(StockStop {
            step,
            looked_at: now,
            person_id: old.person_id.or(planned_by),
        });
        Self { stock_stop, ..self }
    }

    fn build_sold_out(self, now: DateTime<Utc>) -> Self {
        let step = match self.find_stock_step() {
            Some(StockStep::Back) | None => StockStep::Open,
            Some(step) => step,
        };
        let mut stock = self.product.stock;
        stock.is_sold_out = true;
        let product = PostProduct {
            price_read_at: Some(now),
            stock,
            ..self.product.clone()
        };
        Self { product, ..self }.build_step(step, now)
    }

    fn build_in_stock(self, now: DateTime<Utc>) -> Self {
        let is_open = self.is_stock_stopped() && !self.is_plan_over(now);
        match self.find_stock_step() {
            Some(StockStep::Open) if is_open => Self {
                stock_stop: None,
                ..self
            },
            Some(StockStep::Open | StockStep::Wait) => {
                let post = self.build_step(StockStep::Back, now);
                Self { plan: None, ..post }
            }
            _ => self,
        }
    }

    pub fn build_stock_choice(
        self,
        (choice, person_id): (StockChoice, Option<Uuid>),
        now: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        if !self.is_stock_stopped() {
            return Err(DomainError::AlreadyExists(CLOSED_STOP.to_string()));
        }
        let mut post = match choice {
            StockChoice::Anyway => self.build_step(StockStep::Anyway, now),
            StockChoice::Wait => Self {
                plan: None,
                ..self.build_step(StockStep::Wait, now)
            },
        };
        if let Some(stop) = post.stock_stop.as_mut() {
            stop.person_id = person_id.or(stop.person_id);
        }
        Ok(post)
    }

    #[must_use]
    pub fn build_new_stock(self) -> Self {
        let is_kept = self.find_stock_step() == Some(StockStep::Anyway);
        let stock_stop = self.stock_stop.clone().filter(|_| is_kept);
        Self { stock_stop, ..self }
    }
}

pub fn build_shop_post(post: Post, read: &ProductRead, now: DateTime<Utc>) -> Post {
    let has_plan = post.plan.is_some() || post.is_stock_waiting();
    if has_plan && is_sold_out(read) {
        return post.build_sold_out(now);
    }
    let mut claims = post.claims.iter().chain(&post.video.claims);
    let known = if claims.any(|claim| claim.price.is_some()) {
        post
    } else {
        build_price_post(post, read, now)
    };
    match read {
        ProductRead::Found { .. } => known.build_in_stock(now),
        _ => known,
    }
}

#[cfg(test)]
#[path = "post_stock_tests.rs"]
mod tests;
