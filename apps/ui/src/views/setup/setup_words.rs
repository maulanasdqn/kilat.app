use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::BrandSearch;
use crate::api::brand_types::FitReason;
use crate::api::brand_types::RivalBrand;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanView;
use crate::views::country_words::format_country;
use crate::views::format::format_lower_start;
use crate::views::format::format_noun_count;

pub const MAX_TYPES: usize = 3;
pub const MAX_RIVALS: usize = 3;
pub const IDEA_COUNT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrandField {
    Name,
    Offer,
    Types,
    Words,
    Country,
}

impl BrandField {
    pub fn id(self) -> &'static str {
        match self {
            Self::Name => "brand-name",
            Self::Offer => "brand-offer",
            Self::Types => "brand-types",
            Self::Words => "brand-words",
            Self::Country => "brand-country",
        }
    }

    pub fn problem(self) -> &'static str {
        match self {
            Self::Name => "Write the name of your brand",
            Self::Offer => "Write what you sell",
            Self::Types => "Pick at least one type, or write your own",
            Self::Words => "Write what you sell in one or two words",
            Self::Country => "Choose where your buyers live",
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
    let field = if draft.is_service {
        BrandField::Words
    } else {
        BrandField::Types
    };
    draft.product_types.is_empty().then_some(field)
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

pub fn format_reason(reason: &FitReason) -> String {
    match reason {
        FitReason::Follows(name) => format!("You follow {name}"),
        FitReason::Sells(name) => format!("Also sells {}", format_lower_start(name)),
        FitReason::About(name) => format!("About {}", format_lower_start(name)),
    }
}

pub fn format_first_detail(plan: Option<&PlanView>) -> String {
    let start = "Tap an ad that lasts. We write your own version";
    let Some(plan) = plan.filter(|plan| plan.post_credits > 0) else {
        return start.to_string();
    };
    if plan.plan == PlanKind::Trial {
        let left = format_noun_count(plan.credits_left, "credit");
        return format!("{start}, with {} of your {left}", plan.post_credits);
    }
    let count = format_noun_count(plan.post_credits, "credit");
    format!("{start}, with {count}")
}

pub fn format_ideas_title(count: usize) -> String {
    match count {
        0 => "We found no ad that fits yet".to_string(),
        IDEA_COUNT.. => "Three ads you can learn from".to_string(),
        count => format!("We found only {}", format_noun_count(count as i64, "ad")),
    }
}

pub fn format_rivals_action(count: usize) -> String {
    if count == 1 {
        return "Follow this brand".to_string();
    }
    format!("Follow these {count} brands")
}

pub fn format_rival_detail(rival: &RivalBrand, is_service: bool) -> String {
    let count = format_noun_count(rival.ad_count, "ad");
    let topic = format_lower_start(&rival.product_type);
    if is_service {
        format!("{count} about {topic}")
    } else {
        format!("Sells {topic}, {count}")
    }
}

pub fn format_search_topic(search: &BrandSearch) -> String {
    let product_type = format_lower_start(&search.product_type);
    format!("{product_type} in {}", format_country(&search.country.name))
}

pub fn format_voice(tone: &str, language: Option<&str>) -> String {
    match (tone.trim(), language) {
        ("", Some(language)) => language.to_string(),
        (tone, Some(language)) => format!("{tone}, in {language}"),
        (tone, None) => tone.to_string(),
    }
}

#[cfg(test)]
#[path = "setup_words_tests.rs"]
mod tests;
