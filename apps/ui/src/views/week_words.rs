use crate::api::brand_types::BrandNews;
use crate::api::brand_types::NewsState;
use crate::api::brand_types::ProductsWeek;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::is_seen_live;
use crate::views::dates::format_date;
use crate::views::dates::format_moment;
use crate::views::format::format_lower_start;
use crate::views::format::format_noun_count;

const MANY_ADS: i64 = 100;
pub const LONG_DAYS: i64 = 30;
const EACH_NIGHT: &str = "We look for new ads each night";

fn format_news_title(row: &BrandNews) -> String {
    let brand = &row.brand;
    match row.state {
        NewsState::New => format!("{brand} started {}", format_noun_count(row.ad_count, "ad")),
        NewsState::Quiet => format!("{brand} has no new ads"),
        NewsState::Looking => format!("Looking for new ads from {brand}"),
        NewsState::Waiting => format!("Looking for ads from {brand}"),
        NewsState::Failed => format!("We could not look for {brand}"),
    }
}

fn is_lasting(row: &BrandNews) -> bool {
    let is_long = |days: i64| days + 1 >= LONG_DAYS;
    let ad = row.ad.as_ref().filter(|ad| is_seen_live(ad));
    row.state == NewsState::Quiet && ad.and_then(|ad| ad.days_running).is_some_and(is_long)
}

pub fn format_open_title(row: &BrandNews, has_open_ads: bool) -> String {
    if has_open_ads && is_lasting(row) {
        return format!("{} keeps this ad", row.brand);
    }
    format_news_title(row)
}

fn format_news_detail(row: &BrandNews) -> String {
    let title = row.ad.as_ref().map(format_ad_title);
    match (row.state, &row.ad, title) {
        (NewsState::New, _, Some(title)) => format!("Newest: {title}"),
        (NewsState::Waiting, ..) => EACH_NIGHT.to_string(),
        (NewsState::Failed, ..) => "We try again each night".to_string(),
        (_, Some(ad), Some(title)) if is_lasting(row) => {
            format!("{title}, day {}", ad.days_running.unwrap_or_default() + 1)
        }
        (_, Some(ad), Some(title)) if is_seen_live(ad) => match ad.days_running {
            Some(days) => format!("They still pay for {title}, day {}", days + 1),
            None => format!("They still pay for {title}"),
        },
        (_, _, Some(title)) => format!("The last ad that we saw: {title}"),
        (NewsState::Looking, ..) => "This takes a few minutes at most".to_string(),
        _ => "We found no ad from them yet".to_string(),
    }
}

pub fn format_open_detail(row: &BrandNews, has_open_ads: bool) -> String {
    if !has_open_ads && row.state == NewsState::New {
        return "With a plan, you see them today".to_string();
    }
    if has_open_ads || row.live_count == 0 {
        return format_news_detail(row);
    }
    let ads = match row.live_count {
        MANY_ADS.. => format!("{MANY_ADS} or more ads"),
        count => format_noun_count(count, "ad"),
    };
    let object = if row.live_count == 1 { "it" } else { "them" };
    format!("They still pay for {ads}. A plan opens {object}")
}

pub fn format_look(looked_at: Option<&String>) -> String {
    let moment = looked_at.and_then(|time| format_moment(time));
    moment.map_or_else(String::new, |moment| format!("We looked {moment}"))
}

pub fn format_failed(failed_since: Option<&String>) -> Option<String> {
    let day = format_date(failed_since?)?;
    Some(format!(
        "Facebook and Instagram did not open for us since {day}. We try again each night."
    ))
}

pub fn format_products_title(week: &ProductsWeek) -> String {
    let count = format_noun_count(week.total, "new ad");
    match &week.product_type {
        Some(name) => format!("{count} for {}", format_lower_start(name)),
        None => format!("{count} for your brand"),
    }
}

#[cfg(test)]
#[path = "week_words_tests.rs"]
mod tests;
