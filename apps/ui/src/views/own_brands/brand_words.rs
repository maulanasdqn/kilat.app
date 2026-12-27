use crate::api::credit_types::PlanKind;
use crate::api::own_brand_types::BrandLimit;
use crate::api::own_brand_types::BrandOffer;
use crate::api::own_brand_types::OwnBrand;
use crate::api::own_brand_types::OwnBrands;
use crate::api::own_brand_types::SharedCredits;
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreditLine {
    pub text: String,
    pub has_plans_link: bool,
}

fn format_plan_end(plan: PlanKind) -> &'static str {
    match plan {
        PlanKind::Trial => "trial ended",
        PlanKind::Starter | PlanKind::Pro => "plan ended",
    }
}

fn build_shared_line(page: &OwnBrands, shared: &SharedCredits) -> CreditLine {
    let has_brand = |brand: &&OwnBrand| shared.brand_ids.contains(&brand.id);
    let own: Vec<&OwnBrand> = page.brands.iter().filter(has_brand).collect();
    let names = own
        .iter()
        .map(|brand| format_brand_name(brand.name.as_deref()));
    let names = names.collect::<Vec<_>>().join(", ");
    let is_only = page.shared_credits.len() < 2;
    let text = match (shared.ended_plan, is_only) {
        (Some(plan), true) => format!("Your {}", format_plan_end(plan)),
        (Some(plan), false) => format!("{names}: the {}", format_plan_end(plan)),
        (None, true) => format_shared_credits(shared.credits_left),
        (None, false) => {
            let credits = format_noun_count(shared.credits_left, "credit");
            format!("{names}: {credits}")
        }
    };
    CreditLine {
        text,
        has_plans_link: shared.ended_plan.is_some() && own.iter().any(|brand| brand.is_open),
    }
}

pub fn list_credit_lines(page: &OwnBrands) -> Vec<CreditLine> {
    let lines = page.shared_credits.iter();
    lines
        .map(|shared| build_shared_line(page, shared))
        .collect()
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
