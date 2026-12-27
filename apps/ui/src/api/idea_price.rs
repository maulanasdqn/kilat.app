use crate::api::idea_types::IdeaPage;
use crate::api::idea_types::IdeaReason;
use crate::api::idea_types::WeekIdea;

const MOST_ROWS: usize = 5;

impl WeekIdea {
    pub fn has_cards(&self) -> bool {
        matches!(
            self.reason,
            IdeaReason::Lesson {
                is_carousel: true,
                ..
            }
        )
    }
}

impl IdeaPage {
    pub fn get_price(&self, has_cards: bool) -> Option<i64> {
        let cards = self.card_credits.filter(|_| has_cards);
        Some(self.post_credits? + cards.unwrap_or_default())
    }

    pub fn count_credits(&self, rows: &[bool]) -> Option<i64> {
        rows.iter()
            .map(|has_cards| self.get_price(*has_cards))
            .sum()
    }

    fn has_credits(&self, rows: &[bool]) -> bool {
        let sum = self.count_credits(rows).zip(self.credits_left);
        rows.len() <= self.posts_left && sum.is_none_or(|(sum, left)| sum <= left)
    }

    pub fn count_open(&self, rows: &[bool]) -> usize {
        let counts = 1..=rows.len();
        let open = counts.take_while(|count| self.has_credits(&rows[..*count]));
        open.count()
    }

    pub fn count_shown(&self, rows: &[bool]) -> usize {
        self.count_open(rows).min(MOST_ROWS)
    }

    pub fn has_free_row(&self, rows: &[bool]) -> bool {
        rows.len() < MOST_ROWS && self.has_credits(&[rows, &[false]].concat())
    }

    pub fn count_ideas(&self) -> usize {
        let rows: Vec<bool> = self.ideas.iter().map(WeekIdea::has_cards).collect();
        self.count_open(&rows)
    }
}

#[cfg(test)]
#[path = "idea_price_tests.rs"]
mod tests;
