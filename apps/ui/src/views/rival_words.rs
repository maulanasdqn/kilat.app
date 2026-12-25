use crate::api::ad_types::Ad;
use crate::api::brand_types::NewsState;
use crate::api::rival_types::AdOpening;
use crate::api::rival_types::NewGroup;
use crate::api::rival_types::RivalLook;
use crate::api::rival_types::RivalPage;
use crate::views::format::format_noun_count;
use crate::views::week_words::format_failed;
use crate::views::week_words::format_look;

pub fn format_rival_look(look: &RivalLook) -> String {
    match look.state {
        NewsState::Looking => "Looking for new ads now".to_string(),
        NewsState::Failed => format_failed(look.failed_since.as_ref()).unwrap_or_default(),
        _ => format_look(look.looked_at.as_ref()),
    }
}

pub fn format_new_title(page: &RivalPage) -> String {
    match (page.look.state, page.ads.new.count) {
        (_, 1..) => {
            let count = format_noun_count(page.ads.new.count, "ad");
            format!("They started {count} this week")
        }
        (NewsState::Looking, _) if page.total == 0 => {
            "This takes a few minutes at most".to_string()
        }
        (NewsState::Failed, _) => "We could not look for new ads".to_string(),
        (_, _) if page.total == 0 => "We found no ad from them yet".to_string(),
        _ => "No new ads this week".to_string(),
    }
}

pub fn format_shared_word(new: &NewGroup) -> Option<String> {
    let shared = new.word.as_ref()?;
    let word = &shared.word;
    Some(if shared.count == new.count {
        format!("All of them say “{word}”")
    } else {
        format!("{} of them say “{word}”", shared.count)
    })
}

pub fn format_drop_title(count: i64) -> String {
    let count = format_noun_count(count, "product");
    format!("They lowered the price of {count}")
}

pub fn format_long_detail(page: &RivalPage) -> String {
    let (count, live) = (page.ads.long.count, page.ads.live_count);
    if !page.has_all_ads {
        let count = format_noun_count(count, "ad");
        return format!("{count} did not stop for more than 60 days");
    }
    let verb = if count == 1 { "runs" } else { "run" };
    let all = format_noun_count(live, "ad");
    format!("{count} of their {all} {verb} for more than 60 days")
}

pub fn format_run_days(ad: &Ad) -> String {
    let days = ad.days_running.unwrap_or_default();
    format_noun_count(days, "day")
}

pub const fn get_opening_label(opening: AdOpening) -> &'static str {
    match opening {
        AdOpening::Person => "A person who talks",
        AdOpening::Offer => "A price or a gift",
        AdOpening::Question => "A question",
        AdOpening::Number => "A number",
    }
}

#[cfg(test)]
#[path = "rival_words_tests.rs"]
mod tests;
