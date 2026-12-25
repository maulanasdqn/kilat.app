use crate::api::product_calls::ProductChoices;
use crate::views::format::format_count;

const FEW_PRODUCTS: i64 = 8;

pub fn has_search(choices: &ProductChoices) -> bool {
    choices.count > FEW_PRODUCTS || choices.shop_count > choices.count
}

pub fn format_choice_count(choices: &ProductChoices, search: &str) -> String {
    let count = format_count(choices.count);
    if !search.trim().is_empty() {
        return format!("{} of your {count} products", format_count(choices.total));
    }
    if choices.shop_count > choices.count {
        let all = format_count(choices.shop_count);
        return format!("kilat has {count} of your {all} products");
    }
    match choices.count {
        1 => "1 product".to_string(),
        _ => format!("{count} products"),
    }
}

#[cfg(test)]
#[path = "product_words_tests.rs"]
mod tests;
