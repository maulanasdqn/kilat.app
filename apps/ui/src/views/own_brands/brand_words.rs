use crate::api::own_brand_types::BrandOffer;
use crate::api::own_brand_types::OwnBrand;
use crate::clock::format_clock;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::plan::format_bill;
use crate::views::plan::format_plan_name;
use crate::views::publish::format_on_day;

pub const NEW_BRAND: &str = "New brand";

pub fn format_brand_name(name: Option<&str>) -> &str {
    name.unwrap_or(NEW_BRAND)
}

pub fn format_removed_name(name: Option<&str>) -> &str {
    name.unwrap_or("this brand")
}

pub fn format_lost_plans(count: i64) -> Option<String> {
    let posts = format_noun_count(count, "planned post");
    (count > 0).then(|| format!("{posts} will not go out"))
}

pub fn format_brand_line(brand: &OwnBrand) -> String {
    match &brand.wait {
        Some(wait) if wait.has_started => {
            return "Waits. You can still read its posts".to_string();
        }
        Some(wait) => return format!("Open until {}", wait.day),
        None => (),
    }
    if brand.is_open {
        return "Open now".to_string();
    }
    if brand.name.is_none() {
        return "Go on with the setup".to_string();
    }
    if brand.waiting > 0 {
        let verb = if brand.waiting == 1 { "needs" } else { "need" };
        return format!("{} {verb} you", format_noun_count(brand.waiting, "post"));
    }
    match &brand.next_time {
        Some(time) => {
            let day = format_on_day(&time.day);
            format!("Next post {day} at {}", format_clock(&time.time))
        }
        None => "No post is planned".to_string(),
    }
}

pub fn is_waiting(brand: &OwnBrand) -> bool {
    !brand.is_open && brand.wait.is_none() && brand.name.is_some() && brand.waiting > 0
}

pub fn format_shared_credits(credits: i64) -> String {
    format!(
        "All brands share your {}",
        format_noun_count(credits, "credit")
    )
}

pub fn format_offer_title(offer: &BrandOffer) -> String {
    let brands = format_noun_count(offer.brands, "brand");
    format!("{} has {brands}", format_plan_name(offer.plan))
}

pub fn format_offer_price(offer: &BrandOffer) -> String {
    let price = format_bill(offer.cents, &offer.currency);
    let credits = format_count(offer.credits);
    format!("{price} a month. All brands share {credits} credits")
}

#[cfg(test)]
#[path = "brand_words_tests.rs"]
mod tests;
