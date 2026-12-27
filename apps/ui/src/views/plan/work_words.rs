use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffer;
use crate::api::credit_types::PlanOffers;
use crate::api::credit_types::PlanView;
use crate::api::work_types::OwnWork;
use crate::api::work_types::RivalNews;
use crate::views::dates::format_date;
use crate::views::dates::format_recent_day;
use crate::views::format::format_noun_count;
use crate::views::plan::offer_words::format_days;
use crate::views::plan::plan_words::find_shown_plan;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::plan_words::format_plan_name;

pub type WordPair = [String; 2];

fn format_in_brands(count: usize) -> String {
    match count {
        0 | 1 => String::new(),
        count => format!(" in {count} brands"),
    }
}

fn format_posts_and_ads(work: &OwnWork) -> Option<String> {
    let posts = format_noun_count(work.posts, "post");
    let ads = format_noun_count(work.saved_ads, "saved ad");
    let kept = match (work.posts, work.saved_ads) {
        (0, 0) => return None,
        (_, 0) => posts,
        (0, _) => ads,
        _ => format!("{posts} and {ads}"),
    };
    Some(kept + &format_in_brands(work.brands))
}

pub fn format_made_work(work: &OwnWork, days: i64) -> Option<WordPair> {
    let ads = format_noun_count(work.saved_ads, "ad");
    if work.posts == 0 {
        let title = format!("You saved {ads}");
        let line = "They are in Discover, in Saved".to_string();
        return (work.saved_ads > 0).then_some([title, line]);
    }
    let posts = format_noun_count(work.posts, "post");
    let title = format!("You made {posts} in {}", format_days(days));
    let used = match work.used_posts {
        0 if work.posts == 1 => "It waits for you in Create".to_string(),
        0 => "They wait for you in Create".to_string(),
        count if count == work.posts => "You used all of them".to_string(),
        count => format!("You used {count} of them"),
    };
    let saved = if work.saved_ads > 0 {
        format!(", and saved {ads}")
    } else {
        String::new()
    };
    let line = if work.used_posts == 0 && work.saved_ads > 0 {
        format!("You also saved {ads}")
    } else {
        format!("{used}{saved}")
    };
    Some([title, line])
}

pub fn format_rival_news(news: &RivalNews, has_open_ads: bool) -> WordPair {
    let ads = format_noun_count(news.ad_count, "new ad");
    let line = if has_open_ads {
        "This was in the last 7 days"
    } else {
        "With a plan, you see them today"
    };
    [format!("{} started {ads}", news.brand), line.to_string()]
}

pub fn format_plan_advice(offers: &PlanOffers, offer: &PlanOffer) -> String {
    let posts = format!("About {} a month", format_noun_count(offer.posts, "post"));
    if offers.posts_made == 0 {
        return posts;
    }
    format!("{posts}. This is enough for what you do now")
}

pub fn format_end_title(plan: &PlanView) -> String {
    let name = if plan.plan == PlanKind::Trial {
        "trial"
    } else {
        "plan"
    };
    match format_recent_day(&plan.ends_at) {
        Some(day) => format!("Your {name} ended {day}"),
        None => format!("Your {name} ended"),
    }
}

pub fn format_work_left(work: &OwnWork) -> String {
    let Some(kept) = format_posts_and_ads(work) else {
        return "You can still open all your pages".to_string();
    };
    let verb = if work.posts + work.saved_ads == 1 {
        "is still here. You can read it and download it"
    } else {
        "are still here. You can read them and download them"
    };
    format!("Your {kept} {verb}")
}

pub fn format_first_offer(offers: &PlanOffers) -> Option<WordPair> {
    let offer = offers.offers.first()?;
    let price = format_bill(offer.cents, &offers.currency);
    let posts = format_noun_count(offer.posts, "post");
    Some([
        format!("Write new posts, {price} a month"),
        format!("About {posts}. You see the plans before you pay"),
    ])
}

pub fn format_cancel_title(paid: &PaidPlan, current: PlanKind) -> WordPair {
    let name = format_plan_name(find_shown_plan(current, paid));
    let day = format_date(&paid.next_bill_at).unwrap_or_default();
    let line = if paid.is_in_trial {
        format!("You pay nothing. Your free trial goes on until {day}")
    } else {
        format!("You pay nothing more. {name} works until {day}, because you paid for it")
    };
    [format!("Cancel {name}?"), line]
}

pub fn list_kept_rows(work: &OwnWork, since: Option<&str>) -> Vec<WordPair> {
    let mut rows = Vec::new();
    if let Some(kept) = format_posts_and_ads(work) {
        let is_one = work.posts + work.saved_ads == 1;
        let line = if is_one {
            "You can read and download it"
        } else {
            "You can read and download them"
        };
        let line = line.to_string();
        rows.push([format!("You keep your {kept}"), line]);
    }
    let is_later = |time: &&String| since.is_none_or(|since| time.as_str() > since);
    let later: Vec<&String> = work.planned.iter().filter(is_later).collect();
    let brands = work.planned_brands.iter();
    let brands = brands.filter(|times| times.iter().any(|time| is_later(&time)));
    if let Some(day) = later.first().and_then(|time| format_date(time)) {
        let count = format_noun_count(later.len() as i64, "planned post");
        let line = format!("The first one is on {day}. You post it yourself, as you do now");
        let place = format_in_brands(brands.count());
        rows.push([format!("Your {count}{place} can still go out"), line]);
    }
    rows
}

pub fn list_cancel_rows(plan: &PlanView, paid: &PaidPlan, work: &OwnWork) -> Vec<WordPair> {
    let mut rows = list_kept_rows(work, Some(&paid.next_bill_at));
    if plan.credits_left > 0 {
        let credits = format_noun_count(plan.credits_left, "credit");
        let verb = if plan.credits_left == 1 {
            "ends"
        } else {
            "end"
        };
        let line = match plan.posts_left {
            0 => "They are not enough for one more post".to_string(),
            count => {
                let posts = format_noun_count(count, "post");
                format!("Until then, they are enough for {posts}")
            }
        };
        rows.push([format!("Your {credits} {verb}"), line]);
    }
    rows
}

#[cfg(test)]
#[path = "work_words_tests.rs"]
mod tests;
