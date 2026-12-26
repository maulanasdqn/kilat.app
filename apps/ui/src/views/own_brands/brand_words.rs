use crate::api::own_brand_types::BrandLimit;
use crate::api::own_brand_types::BrandOffer;
use crate::api::own_brand_types::OwnBrand;
use crate::api::own_brand_types::OwnBrands;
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
    if brand.name.is_none() || brand.is_in_setup {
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

pub fn list_credit_lines(page: &OwnBrands) -> Vec<String> {
    if page.shared_credits.len() < 2 {
        return page
            .credits_left
            .map(format_shared_credits)
            .into_iter()
            .collect();
    }
    let lines = page.shared_credits.iter().map(|shared| {
        let own = page.brands.iter();
        let own = own.filter(|brand| shared.brand_ids.contains(&brand.id));
        let names: Vec<&str> = own
            .map(|brand| format_brand_name(brand.name.as_deref()))
            .collect();
        let credits = format_noun_count(shared.credits_left, "credit");
        format!("{}: {credits}", names.join(", "))
    });
    lines.collect()
}

fn format_shared_credits(credits: i64) -> String {
    format!(
        "All brands share your {}",
        format_noun_count(credits, "credit")
    )
}

pub fn format_offer_title(offer: &BrandOffer) -> String {
    format_limit(BrandLimit {
        plan: offer.plan,
        brands: offer.brands,
    })
}

pub fn format_limit(limit: BrandLimit) -> String {
    let brands = format_noun_count(limit.brands, "brand");
    format!("{} has {brands}", format_plan_name(limit.plan))
}

pub fn format_wait_note(limit: Option<BrandLimit>) -> String {
    let reason = limit.map_or("Your plan has fewer brands".to_string(), format_limit);
    format!("{reason}. You can read and download these posts, but no post goes out")
}

pub const fn format_other_brands(count: i64) -> &'static str {
    if count > 1 {
        "Your other brands stay as they are"
    } else {
        "Your other brand stays as it is"
    }
}

pub fn format_offer_price(offer: &BrandOffer) -> String {
    let price = format_bill(offer.cents, &offer.currency);
    let credits = format_count(offer.credits);
    format!("{price} a month. All brands share {credits} credits")
}

#[cfg(test)]
#[path = "brand_words_tests.rs"]
mod tests;
