use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::product_type::find_types;
use super::week_idea::{IdeaSources, WeekIdea, CAROUSEL_KEY, MOST_IDEAS};
use super::weekly_posts::FewReason;

fn is_same_post(idea: &WeekIdea, other: &WeekIdea) -> bool {
    idea.like_id.is_some() && other.like_id == idea.like_id
}

fn is_same_product(idea: &WeekIdea, other: &WeekIdea) -> bool {
    idea.product_id.is_some() && other.product_id == idea.product_id
}

fn has_own_product(idea: &WeekIdea) -> bool {
    idea.ad_id.is_none() && idea.like_id.is_none() && idea.question_id.is_none()
}

fn find_open_place(list: &[WeekIdea], chosen: &[WeekIdea]) -> Option<usize> {
    let has_other = |idea: &WeekIdea| {
        let is_same = |other| is_same_post(idea, other) || is_same_product(idea, other);
        !chosen.iter().any(is_same)
    };
    let has_other_kind = |idea: &WeekIdea| {
        let is_same = |other: &WeekIdea| {
            let is_own = has_own_product(other) == has_own_product(idea);
            is_same_post(idea, other) || (is_same_product(idea, other) && is_own)
        };
        !chosen.iter().any(is_same)
    };
    let place = list.iter().position(has_other);
    place.or_else(|| list.iter().position(has_other_kind))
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

    fn list_kinds(&self, now: DateTime<Utc>) -> [Vec<WeekIdea>; 8] {
        let mut kinds = [
            self.find_lesson_idea(now).into_iter().collect(),
            self.list_new_products(now),
            self.list_back_products(now),
            self.list_ad_ideas(now),
            self.list_quiet_products(now),
            self.list_brand_angles(now),
            self.list_question_ideas(),
            self.list_best_posts(now),
        ];
        for list in &mut kinds {
            list.retain(|idea: &WeekIdea| !self.hidden.contains(&idea.key));
        }
        kinds
    }

    fn select_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let mut kinds = self.list_kinds(now);
        let mut chosen: Vec<WeekIdea> = Vec::new();
        loop {
            let count = chosen.len();
            for list in &mut kinds {
                if chosen.len() == MOST_IDEAS {
                    return chosen;
                }
                let Some(place) = find_open_place(list, &chosen) else {
                    continue;
                };
                let mut idea = list.remove(place);
                let fit = self.find_fit_product(&idea, &chosen);
                idea.product_id = idea.product_id.or(fit);
                chosen.push(idea);
            }
            if chosen.len() == count {
                return chosen;
            }
        }
    }

    pub fn list_post_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let mut own = self.clone();
        own.hidden.push(CAROUSEL_KEY.to_string());
        own.list_ideas(now)
    }

    pub fn list_ready_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        if self.must_add_picture {
            return Vec::new();
        }
        self.list_post_ideas(now)
    }

    pub fn find_few_reason(&self) -> FewReason {
        if self.must_add_picture {
            FewReason::Picture
        } else {
            FewReason::Ideas
        }
    }

    pub fn list_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let is_empty = self.products.is_empty() && self.subject.is_none();
        if is_empty && !self.must_add_picture {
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
        self.set_angles(&mut ideas, now);
        ideas
    }
}
