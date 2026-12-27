use crate::api::idea_types::IdeaPage;
use crate::views::format::format_noun_count;

fn format_works(posts: usize, noun: &str) -> String {
    format_noun_count(i64::try_from(posts).unwrap_or(i64::MAX), noun)
}

pub fn format_mixed_posts(count: usize, cards: usize) -> String {
    match (count.saturating_sub(cards), cards) {
        (posts, 0) => format_works(posts, "post"),
        (0, cards) => format_works(cards, "carousel"),
        (posts, cards) => format!(
            "{} and {}",
            format_works(posts, "post"),
            format_works(cards, "carousel")
        ),
    }
}

pub fn count_cards(rows: &[bool]) -> usize {
    rows.iter().filter(|has_cards| **has_cards).count()
}

pub fn format_idea_price(page: &IdeaPage) -> Option<String> {
    let price = page.get_price(true)?;
    Some(format_noun_count(price, "credit"))
}

pub fn format_write_label(rows: &[bool], page: &IdeaPage) -> String {
    let label = format!(
        "Write {}",
        format_mixed_posts(rows.len(), count_cards(rows))
    );
    match page.count_credits(rows) {
        Some(credits) => format!("{label}, {}", format_noun_count(credits, "credit")),
        None => label,
    }
}

#[cfg(test)]
#[path = "price_words_tests.rs"]
mod tests;
