use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::marketing::Product;
use super::post::{Post, PostProduct};
use super::product_angle::{ProductAngle, ANGLES};
use super::week_idea::{IdeaReason, IdeaSources, WeekIdea, REST_DAYS};

const NEW_DAYS: i64 = 14;

fn is_new_day(day: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    day.is_some_and(|day| day <= now && now - day <= Duration::days(NEW_DAYS))
}

fn build_start(product: &Product) -> String {
    format!("product:{}", product.id)
}

fn select_angle(free: &[ProductAngle], taken: &[ProductAngle]) -> Option<ProductAngle> {
    let mut open = free.iter().filter(|angle| !taken.contains(angle));
    open.next().or_else(|| free.first()).copied()
}

impl PostProduct {
    pub fn is_new(&self, now: DateTime<Utc>) -> bool {
        is_new_day(self.launched_at, now)
    }
}

impl IdeaSources {
    pub(super) fn list_by_picture(&self) -> Vec<&Product> {
        let mut products: Vec<&Product> = self.products.iter().collect();
        products.sort_by_key(|product| !product.has_picture());
        products
    }

    fn find_last_post(&self, product: &Product) -> Option<&Post> {
        let used = self.list_used();
        let own = used.filter(|post| post.product.id == Some(product.id));
        own.max_by_key(|post| post.created_at)
    }

    pub(super) fn is_angle_free(
        &self,
        (product_id, start): (Option<Uuid>, &str),
        (angle, now): (ProductAngle, DateTime<Utc>),
    ) -> bool {
        let since = now - Duration::days(REST_DAYS);
        let is_same = |post: &Post| {
            let is_angle = post.product.id == product_id && post.angle == Some(angle);
            is_angle && post.created_at > since
        };
        !self.hidden.contains(&angle.build_key(start)) && !self.list_used().any(is_same)
    }

    fn count_hidden(&self, product: &Product) -> usize {
        let start = build_start(product);
        let hidden = self.hidden.iter().filter(|key| key.starts_with(&start));
        hidden.count()
    }

    fn list_free_angles(&self, product: &Product, now: DateTime<Utc>) -> Vec<ProductAngle> {
        let start = build_start(product);
        let gift = product.is_gift().then_some(ProductAngle::Gift);
        let all = gift.into_iter().chain(ANGLES);
        let owner = (Some(product.id), start.as_str());
        all.filter(|angle| self.is_angle_free(owner, (*angle, now)))
            .collect()
    }

    pub(super) fn list_new_products(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let products = self.list_by_picture().into_iter();
        let new = products.filter(|row| {
            let is_new = is_new_day(row.details.launched_at, now);
            is_new && self.find_last_post(row).is_none()
        });
        let ideas = new.filter_map(|product| {
            let launched_at = product.details.launched_at?;
            let reason = IdeaReason::NewProduct { launched_at };
            let key = format!("{}:new", build_start(product));
            Some(WeekIdea::build_product(product, (key, reason)))
        });
        ideas.collect()
    }

    fn has_post_since(&self, product: &Product, since: DateTime<Utc>) -> bool {
        let last = self.find_last_post(product);
        last.is_some_and(|post| post.created_at >= since)
    }

    pub(super) fn list_back_products(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let products = self.list_by_picture().into_iter();
        let ideas = products.filter_map(|product| {
            let back = product.back.filter(|_| product.details.is_open())?;
            let is_recent = is_new_day(Some(back.at), now);
            (is_recent && !self.has_post_since(product, back.at)).then_some(())?;
            let reason = IdeaReason::BackInStock {
                sold_days: back.sold_days,
                back_at: back.at,
            };
            let key = format!("{}:back:{}", build_start(product), back.at.date_naive());
            Some(WeekIdea::build_product(product, (key, reason)))
        });
        ideas.collect()
    }

    pub(super) fn list_quiet_products(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let mut rows: Vec<(Option<&Post>, &Product)> = self
            .list_by_picture()
            .into_iter()
            .map(|product| (self.find_last_post(product), product))
            .filter(|(last, row)| last.is_some() || !is_new_day(row.details.launched_at, now))
            .collect();
        rows.sort_by_key(|(last, row)| {
            let last = last.map(|post| post.created_at);
            (self.count_hidden(row), last)
        });
        let ideas = rows.into_iter().filter_map(|(last, product)| {
            let angle = *self.list_free_angles(product, now).first()?;
            let reason = IdeaReason::QuietProduct {
                place: product.details.sales_rank,
                angle,
                last_days: last.map(|post| (now - post.created_at).num_days().max(0)),
                is_again: last.is_some_and(|post| post.angle == Some(angle)),
            };
            let key = angle.build_key(&build_start(product));
            Some(WeekIdea::build_product(product, (key, reason)))
        });
        ideas.collect()
    }

    pub(super) fn set_angles(&self, ideas: &mut [WeekIdea], now: DateTime<Utc>) {
        let mut taken: Vec<ProductAngle> = Vec::new();
        for idea in ideas {
            let mut products = self.products.iter();
            let product = products.find(|row| Some(row.id) == idea.product_id);
            let (
                Some(product),
                IdeaReason::QuietProduct {
                    angle, is_again, ..
                },
            ) = (product, &mut idea.reason)
            else {
                continue;
            };
            let free = self.list_free_angles(product, now);
            let Some(chosen) = select_angle(&free, &taken) else {
                continue;
            };
            let last = self.find_last_post(product);
            *is_again = last.is_some_and(|post| post.angle == Some(chosen));
            *angle = chosen;
            idea.key = chosen.build_key(&build_start(product));
            taken.push(chosen);
        }
    }
}

#[cfg(test)]
#[path = "product_ideas_tests.rs"]
pub(super) mod tests;
