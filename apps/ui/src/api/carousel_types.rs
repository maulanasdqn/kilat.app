use serde::Deserialize;
use serde::Serialize;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::api::post_types::PostState;
use crate::views::paged_list::encode_query_value;

pub const MAX_LARGE: usize = 60;
pub const MAX_SMALL: usize = 90;
pub const MIN_CARDS: usize = 2;
const MOST_ON_X: usize = 4;
const CHECK_SIGN: &str = "does not say each sentence";
const CARDS_NEXT: &str = "Your words are ready. kilat can make the pictures now";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub large: String,
    pub small: String,
    pub color: String,
    pub image_key: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CardColor {
    pub name: String,
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Carousel {
    pub state: PostState,
    pub problem: Option<String>,
    pub cards: Vec<Card>,
    pub colors: Vec<CardColor>,
    pub is_used: bool,
    #[serde(default)]
    pub is_wanted: bool,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CardsAnswer {
    pub post: Post,
    pub claim: Option<PostClaim>,
}

impl Carousel {
    pub fn is_writing(&self) -> bool {
        self.state == PostState::Writing
    }

    fn build_version(&self) -> String {
        let letters = self.updated_at.chars();
        letters.filter(char::is_ascii_alphanumeric).collect()
    }
}

impl Post {
    pub fn find_carousel(&self) -> Option<&Carousel> {
        let carousel = self.carousel.as_ref().filter(|carousel| carousel.is_used);
        carousel.filter(|carousel| carousel.is_writing() || !carousel.cards.is_empty())
    }

    pub fn is_writing(&self) -> bool {
        let carousel = self.carousel.as_ref();
        self.state == PostState::Writing || carousel.is_some_and(Carousel::is_writing)
    }

    pub fn is_first_write(&self) -> bool {
        self.words.is_empty() && self.state == PostState::Writing
    }

    pub fn is_making_cards(&self) -> bool {
        self.find_carousel().is_some_and(Carousel::is_writing)
    }

    pub fn find_card_problem(&self) -> Option<String> {
        let carousel = self.carousel.as_ref()?;
        let problem = carousel.problem.clone()?;
        let has_cards = !carousel.cards.is_empty();
        if problem.contains(CHECK_SIGN) && self.claims.is_empty() {
            return (!has_cards).then(|| CARDS_NEXT.to_string());
        }
        let price = if carousel.is_wanted {
            "You did not pay for them"
        } else {
            "It cost nothing"
        };
        (!has_cards).then(|| format!("{problem} {price}"))
    }

    pub fn has_lost_cards(&self) -> bool {
        let is_copy = self.article.copy_of.is_some() && !self.is_article();
        let is_copy = is_copy || self.has_wanted_cards();
        let is_open = self.plan.is_none() && !self.is_out();
        is_copy && is_open && !self.is_writing() && self.find_card_problem().is_some()
    }

    pub fn find_first_card(&self) -> Option<Card> {
        self.find_carousel()?.cards.first().cloned()
    }

    pub fn has_wanted_cards(&self) -> bool {
        self.carousel
            .as_ref()
            .is_some_and(|carousel| carousel.is_wanted)
    }

    pub fn count_cards(&self) -> usize {
        let carousel = self.find_carousel();
        carousel.map_or(0, |carousel| carousel.cards.len())
    }

    pub fn list_card_paths(&self, place: Option<PostPlace>) -> Vec<String> {
        let cards = self.list_place_cards(place).into_iter();
        cards.map(|(_, path)| path).collect()
    }

    pub fn list_place_cards(&self, place: Option<PostPlace>) -> Vec<(usize, String)> {
        let Some(carousel) = self.find_carousel() else {
            return Vec::new();
        };
        if place == Some(PostPlace::Wordpress) {
            return Vec::new();
        }
        let mut places: Vec<usize> = (0..carousel.cards.len()).collect();
        while place == Some(PostPlace::X) && places.len() > MOST_ON_X {
            places.remove(places.len() - 2);
        }
        let (id, version) = (&self.id, carousel.build_version());
        let build = |place| {
            let path = format!("/api/v1/posts/{id}/carousel/{place}?version={version}");
            (place, path)
        };
        places.into_iter().map(build).collect()
    }

    pub fn has_shown_files(&self) -> bool {
        self.find_carousel().is_some() || !self.list_work_files().is_empty()
    }

    pub fn build_preview_path(&self, (place, card): (usize, &Card)) -> String {
        let version = self.carousel.as_ref().map(Carousel::build_version);
        let mut path = format!(
            "/api/v1/posts/{}/carousel/preview?place={place}&large={}&small={}&color={}&version={}",
            self.id,
            encode_query_value(&card.large),
            encode_query_value(&card.small),
            encode_query_value(&card.color),
            version.unwrap_or_default(),
        );
        if let Some(key) = &card.image_key {
            path.push_str("&image_key=");
            path.push_str(&encode_query_value(key));
        }
        path
    }
}

#[cfg(test)]
#[path = "carousel_types_tests.rs"]
mod tests;
