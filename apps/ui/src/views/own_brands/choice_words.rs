use crate::api::own_brand_types::BrandChoice;
use crate::api::own_brand_types::ChoiceBrand;
use crate::views::format::format_noun_count;
use crate::views::plan::format_plan_name;

fn format_all(count: usize) -> String {
    if count == 2 {
        return "both".to_string();
    }
    format!("all {count}")
}

pub fn format_choice_line(choice: &BrandChoice) -> String {
    let plan = format_plan_name(choice.plan);
    let brands = format_noun_count(choice.max, "brand");
    let next = match &choice.last_day {
        Some(day) => format!("You keep {} until {day}", format_all(choice.brands.len())),
        None => "Choose the one that stays open".to_string(),
    };
    format!("{plan} has {brands}. {next}")
}

pub fn format_brand_posts(brand: &ChoiceBrand) -> String {
    let posts = format_noun_count(brand.posts, "post");
    match (brand.posts, brand.planned) {
        (0, _) => "No posts yet".to_string(),
        (_, 0) => posts,
        (_, planned) => format!("{posts}, {planned} planned"),
    }
}

pub fn format_choice_loss(choice: &BrandChoice, chosen_id: &str) -> Option<String> {
    let others = choice.brands.iter().filter(|brand| brand.id != chosen_id);
    let count: i64 = others.map(|brand| brand.lost_plans).sum();
    let posts = format_noun_count(count, "planned post");
    (count > 0 && choice.max == 1).then(|| format!("{posts} of the other brands will not go out"))
}

pub fn format_old_plan(choice: &BrandChoice) -> Option<String> {
    let plan = format_plan_name(choice.old_plan?);
    let all = format_all(choice.brands.len());
    Some(format!("Stay on {plan} with {all} brands"))
}

#[cfg(test)]
#[path = "choice_words_tests.rs"]
mod tests;
