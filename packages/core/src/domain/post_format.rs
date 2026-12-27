use super::carousel::Card;
use super::moved_work::WorkType;
use super::post::Post;

impl Post {
    pub fn is_carousel(&self) -> bool {
        let moved = self.moved.as_ref();
        let is_moved = moved.is_some_and(|work| work.kind == WorkType::Carousel);
        is_moved || !self.list_cards().is_empty()
    }

    pub fn is_picture(&self) -> bool {
        let moved = self.moved.as_ref();
        let is_other = moved.is_some_and(|work| work.kind.is_video());
        !is_other && self.article.is_none() && !self.is_carousel()
    }

    pub fn must_get_cards(&self) -> bool {
        let carousel = self.carousel.as_ref();
        let is_empty = carousel.is_some_and(|row| row.is_wanted && row.cards.is_empty());
        is_empty && self.words.is_empty()
    }

    pub fn list_cards(&self) -> &[Card] {
        let carousel = self.carousel.as_ref().filter(|carousel| carousel.is_used);
        carousel.map_or(&[], |carousel| &carousel.cards)
    }
}
