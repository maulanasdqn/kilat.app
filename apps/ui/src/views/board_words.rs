use crate::api::ad_types::Ad;
use crate::api::folder_types::BoardAnswer;
use crate::api::folder_types::Bookmark;
use crate::api::folder_types::Folder;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::find_ad_state;
use crate::views::ad_words::format_added_line;
use crate::views::ad_words::format_first_found;
use crate::views::ad_words::is_seen_live;
use crate::views::ad_words::ADDED_SOURCE;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;

pub fn format_board_line(folder: &Folder) -> String {
    let count = match folder.bookmark_count {
        0 => "No ideas yet".to_string(),
        count => format_noun_count(count, "idea"),
    };
    if folder.share_token.is_some() {
        return format!("{count}. People with the link can see this");
    }
    format!("{count}. Only you can see this")
}

pub fn format_saved_run(ad: &Ad) -> String {
    let brand = find_ad_brand(ad);
    if ad.source == ADDED_SOURCE {
        return format_added_line(ad);
    }
    let days = ad.days_running.filter(|days| *days > 0);
    let Some(days) = days.map(|days| format_noun_count(days, "day")) else {
        return format!("{brand}. {}", format_first_found(ad.days_since_found));
    };
    if ad.is_stopped {
        return format!("{brand}, stopped after {days}. We keep it here for you");
    }
    if is_seen_live(ad) {
        return format!("{brand}, running for {days}");
    }
    match find_ad_state(ad) {
        Some(state) => format!("{brand}, ran for {days}. {state}"),
        None => format!("{brand}, ran for {days}"),
    }
}

pub fn format_item_line(bookmark: &Bookmark) -> String {
    match (&bookmark.ad, bookmark.kind.as_str()) {
        (Some(ad), _) => format_saved_run(ad),
        (None, "shop") => "A shop".to_string(),
        (None, "product") => "A product".to_string(),
        (None, _) => "An ad".to_string(),
    }
}

pub fn format_saved_day(bookmark: &Bookmark) -> Option<String> {
    let is_added = |ad: &Ad| ad.source == ADDED_SOURCE;
    let day = format_date(&bookmark.created_at)?;
    (!bookmark.ad.as_ref().is_some_and(is_added)).then(|| format!("Saved on {day}"))
}

pub fn format_like_line(answers: &[BoardAnswer]) -> Option<String> {
    let count = answers
        .iter()
        .filter(|answer| answer.kind == "like")
        .count();
    match count {
        0 => None,
        1 => Some("1 person likes this".to_string()),
        many => Some(format!("{many} people like this")),
    }
}

pub fn list_comments(answers: &[BoardAnswer]) -> Vec<(String, String)> {
    let comments = answers.iter().filter_map(|answer| {
        let name = answer.name.clone();
        let text = answer.text.clone()?;
        Some((name.unwrap_or_else(|| "Someone".to_string()), text))
    });
    comments.collect()
}

pub fn build_share_link(origin: &str, token: &str) -> String {
    format!("{origin}/shared/{token}")
}

#[cfg(test)]
#[path = "board_words_tests.rs"]
mod tests;
