use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::FitReason;
use crate::views::format::format_noun_count;

pub const MAX_TYPES: usize = 3;
pub const MAX_RIVALS: usize = 3;
pub const IDEA_COUNT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrandField {
    Name,
    Offer,
    Types,
}

impl BrandField {
    pub fn id(self) -> &'static str {
        match self {
            Self::Name => "brand-name",
            Self::Offer => "brand-offer",
            Self::Types => "brand-types",
        }
    }

    pub fn problem(self) -> &'static str {
        match self {
            Self::Name => "Write the name of your brand",
            Self::Offer => "Write what you sell",
            Self::Types => "Pick at least one type, or write your own",
        }
    }
}

pub fn find_missing_field(draft: &BrandDetails) -> Option<BrandField> {
    if draft.name.trim().is_empty() {
        return Some(BrandField::Name);
    }
    if draft.offer.trim().is_empty() {
        return Some(BrandField::Offer);
    }
    draft.product_types.is_empty().then_some(BrandField::Types)
}

pub fn set_choice(chosen: &mut Vec<String>, name: &str, limit: usize) {
    let is_same = |other: &String| other.to_lowercase() == name.to_lowercase();
    if chosen.iter().any(is_same) {
        chosen.retain(|other| !is_same(other));
    } else if chosen.len() < limit {
        chosen.push(name.to_string());
    }
}

pub fn list_type_choices(chosen: &[String], known: &[String]) -> Vec<String> {
    let mut choices = chosen.to_vec();
    for name in known {
        if !choices.contains(name) {
            choices.push(name.clone());
        }
    }
    choices
}

fn format_lower_start(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_lowercase().collect::<String>() + letters.as_str()
    })
}

pub fn format_reason(reason: &FitReason) -> String {
    match reason {
        FitReason::Follows(name) => format!("You follow {name}"),
        FitReason::Sells(name) => format!("Also sells {}", format_lower_start(name)),
    }
}

pub fn format_ideas_title(count: usize) -> String {
    match count {
        0 => "We found no ad that fits yet".to_string(),
        IDEA_COUNT.. => "Three ads to learn from".to_string(),
        count => format!("We found only {}", format_noun_count(count as i64, "ad")),
    }
}

pub fn format_rivals_action(count: usize) -> String {
    if count == 0 {
        return "Show my ideas".to_string();
    }
    let word = if count == 1 { "brand" } else { "brands" };
    format!("Follow {count} {word} and show my ideas")
}

#[cfg(test)]
#[path = "setup_words_tests.rs"]
mod tests;
