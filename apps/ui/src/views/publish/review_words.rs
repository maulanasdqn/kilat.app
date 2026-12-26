use crate::api::plan_types::NewTime;
use crate::api::plan_types::PlanTime;
use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostReview;
use crate::api::post_types::Post;
use crate::clock::format_clock;
use crate::views::dates::format_date;
use crate::views::publish::plan_words::join_places;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanChoice {
    pub places: Vec<PostPlace>,
    pub time: PlanTime,
}

impl PlanChoice {
    pub fn build(post: &Post, review: &PostReview) -> Self {
        let places = post.plan.as_ref().map(|plan| plan.places.clone());
        Self {
            places: places.unwrap_or_else(|| review.places.clone()),
            time: post
                .plan_time
                .clone()
                .unwrap_or_else(|| review.time.clone()),
        }
    }

    #[must_use]
    pub fn build_moved(&self, places: Vec<PostPlace>, (date, time): (String, String)) -> Self {
        let day = if date == self.time.date {
            self.time.day.clone()
        } else {
            format_date(&date).unwrap_or_else(|| date.clone())
        };
        let zone_name = self.time.zone_name.clone();
        Self {
            places,
            time: PlanTime {
                date,
                day,
                time,
                zone_name,
            },
        }
    }

    pub fn build_time(&self) -> NewTime {
        NewTime::At {
            date: self.time.date.clone(),
            time: self.time.time.clone(),
        }
    }

    pub fn format_line(&self) -> String {
        let places = join_places(&self.places);
        format!(
            "{places}, {} {}",
            self.time.day,
            format_clock(&self.time.time)
        )
    }
}

pub fn is_picture_open(post: &Post, places: &[PostPlace]) -> bool {
    let picture_places = [PostPlace::Instagram, PostPlace::Tiktok];
    let has_picture = post.product.image_source().is_some() || post.has_shown_files();
    !has_picture && places.iter().any(|place| picture_places.contains(place))
}

pub fn format_check_line(post: &Post) -> Option<&'static str> {
    if post.has_open_claim() || post.is_price_old {
        return None;
    }
    if post.price_ends_at.is_some() {
        return Some("The price matches your shop today");
    }
    Some("No sentence needs a check")
}

#[cfg(test)]
#[path = "review_words_tests.rs"]
mod tests;
