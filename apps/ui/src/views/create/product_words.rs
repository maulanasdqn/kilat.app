use crate::api::media::find_image_source;
use crate::api::post_types::PostProduct;
use crate::api::product_calls::ProductChoices;
use crate::views::format::format_count;
use crate::views::format::format_price;

const FEW_PRODUCTS: i64 = 8;

const SOLD_OUT: &str = "Sold out";

impl PostProduct {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }

    pub fn format_price(&self) -> Option<String> {
        let price = format_price(Some(self.price?), &self.currency);
        Some(if self.has_more_prices {
            format!("From {price}")
        } else {
            price
        })
    }

    pub fn format_line(&self, suffix: &str) -> Option<String> {
        if self.is_sold_out {
            return Some(SOLD_OUT.to_string());
        }
        self.format_price().map(|price| format!("{price}{suffix}"))
    }
}

pub fn set_small_start(price: &str) -> String {
    price.replacen("From ", "from ", 1)
}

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
