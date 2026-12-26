use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::left_match::LeftOut;
use super::marketing::{Ad, Product};
use super::post::{Post, PostProduct};
use super::post_lesson::PostOpening;
use super::post_picture::PostPicture;
use super::post_result::PostResult;
use super::product_angle::ProductAngle;
use super::product_type::find_types;

pub const MOST_IDEAS: usize = 4;
pub const HIDE_DAYS: i64 = 28;
pub const LONG_AD_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReason {
    Lesson {
        opening: PostOpening,
        percent: i64,
    },
    NewProduct {
        launched_at: DateTime<Utc>,
    },
    Ad {
        brand: Option<String>,
        days: Option<i64>,
        line: String,
        is_saved: bool,
    },
    QuietProduct {
        place: Option<i32>,
        angle: ProductAngle,
    },
    Subject {
        line: String,
    },
    BestPost {
        percent: i64,
        posted_at: DateTime<Utc>,
        line: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct WeekIdea {
    pub key: String,
    pub reason: IdeaReason,
    pub product_id: Option<Uuid>,
    pub ad_id: Option<Uuid>,
    pub like_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<PostPicture>,
}

#[derive(Debug, Clone)]
pub struct IdeaAd {
    pub ad: Ad,
    pub is_saved: bool,
}

impl IdeaAd {
    pub fn is_open(&self, left_out: LeftOut) -> bool {
        let details = &self.ad.details;
        let body = details.body.as_deref().unwrap_or_default();
        !left_out.is_in(&format!("{}\n{body}", details.title))
    }
}

#[derive(Debug, Clone, Default)]
pub struct IdeaSources {
    pub results: Vec<PostResult>,
    pub posts: Vec<Post>,
    pub products: Vec<Product>,
    pub ads: Vec<IdeaAd>,
    pub subject: Option<PostProduct>,
    pub pictures: Vec<PostPicture>,
    pub hidden: Vec<String>,
}

impl WeekIdea {
    pub(super) fn build(key: String, reason: IdeaReason) -> Self {
        Self {
            key,
            reason,
            product_id: None,
            ad_id: None,
            like_id: None,
            picture: None,
        }
    }

    pub(super) fn build_product(product: &Product, reason: IdeaReason) -> Self {
        Self {
            product_id: Some(product.id),
            ..Self::build(format!("product:{}", product.id), reason)
        }
    }
}

impl IdeaSources {
    fn find_fit_product(&self, idea: &WeekIdea, chosen: &[WeekIdea]) -> Option<Uuid> {
        let ad = self.ads.iter().find(|row| Some(row.ad.id) == idea.ad_id)?;
        let mut products = self.list_by_picture().into_iter();
        let found = products.find(|product| {
            let is_used = chosen.iter().any(|row| row.product_id == Some(product.id));
            let types = find_types(&product.details.title);
            let mut wanted = ad.ad.product_types.iter();
            !is_used && wanted.any(|name| types.contains(&name.as_str()))
        });
        found.map(|product| product.id)
    }

    fn find_free_product(&self, used: &[Uuid]) -> Option<Uuid> {
        let products = self.list_by_picture();
        let mut rows = products.iter();
        let free = rows.find(|product| !used.contains(&product.id));
        free.or_else(|| products.first()).map(|product| product.id)
    }

    fn select_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let mut lists = [
            self.find_lesson_idea(now).into_iter().collect(),
            self.list_new_products(now),
            self.list_ad_ideas(),
            self.list_quiet_products(now),
            self.find_subject_idea(now).into_iter().collect(),
            self.list_best_posts(now),
        ]
        .map(Vec::into_iter);
        let mut chosen: Vec<WeekIdea> = Vec::new();
        loop {
            let count = chosen.len();
            for list in &mut lists {
                let is_open = |idea: &WeekIdea| {
                    let is_same = |other: &WeekIdea| {
                        let is_same_product = other.product_id == idea.product_id;
                        let is_same_post = other.like_id == idea.like_id;
                        (idea.product_id.is_some() && is_same_product)
                            || (idea.like_id.is_some() && is_same_post)
                    };
                    !self.hidden.contains(&idea.key) && !chosen.iter().any(is_same)
                };
                if chosen.len() == MOST_IDEAS {
                    return chosen;
                }
                let Some(mut idea) = list.find(is_open) else {
                    continue;
                };
                let fit = self.find_fit_product(&idea, &chosen);
                idea.product_id = idea.product_id.or(fit);
                chosen.push(idea);
            }
            if chosen.len() == count {
                return chosen;
            }
        }
    }

    pub fn list_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        if self.products.is_empty() && self.subject.is_none() {
            return Vec::new();
        }
        let mut ideas = self.select_ideas(now);
        let own = ideas.iter().filter_map(|idea| idea.product_id);
        let mut used: Vec<Uuid> = own.collect();
        for idea in &mut ideas {
            if idea.product_id.is_none() {
                idea.product_id = self.find_free_product(&used);
                used.extend(idea.product_id);
            }
        }
        self.set_pictures(&mut ideas);
        self.set_angles(&mut ideas);
        ideas
    }
}

#[cfg(test)]
#[path = "week_idea_tests.rs"]
mod tests;
