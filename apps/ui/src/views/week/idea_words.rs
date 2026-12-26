use crate::api::idea_types::IdeaPage;
use crate::api::idea_types::IdeaReason;
use crate::api::idea_types::ProductAngle;
use crate::api::result_types::PostOpening;
use crate::views::dates::format_month;
use crate::views::dates::format_recent_day;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::results::UsualLevel;

const PART: i64 = 100;

fn format_lesson_idea(opening: PostOpening, product: Option<&str>) -> String {
    let subject = product.unwrap_or("your brand");
    match opening {
        PostOpening::Question => format!("Ask a question about {subject}"),
        PostOpening::Number => format!("Start with a number about {subject}"),
        PostOpening::Plain => format!("Say one simple thing about {subject}"),
    }
}

fn format_angle(angle: ProductAngle, name: &str) -> String {
    match angle {
        ProductAngle::Reason => format!("Say why people buy {name}"),
        ProductAngle::Use => format!("Show how to use {name}"),
        ProductAngle::Question => format!("Answer one question about {name}"),
        ProductAngle::Detail => format!("Show one detail of {name}"),
        ProductAngle::Person => format!("Say who {name} is for"),
        ProductAngle::Moment => format!("Show a good moment for {name}"),
        ProductAngle::Start => format!("Say what to know before you buy {name}"),
        ProductAngle::Gift => format!("Say who {name} is a good gift for"),
    }
}

fn format_brand_angle(angle: ProductAngle, line: &str) -> String {
    match angle {
        ProductAngle::Reason => format!("Say why people choose {line}"),
        ProductAngle::Use => format!("Show how people use {line}"),
        ProductAngle::Person => format!("Say who needs {line}"),
        ProductAngle::Start => format!("Say how to start with {line}"),
        angle => format_angle(angle, line),
    }
}

pub fn format_idea_title(reason: &IdeaReason, product: Option<&str>) -> String {
    let name = product.unwrap_or("your product");
    match reason {
        IdeaReason::Lesson { opening, .. } => format_lesson_idea(*opening, product),
        IdeaReason::NewProduct { .. } => format!("Show the new {name}"),
        IdeaReason::Ad { line, .. } => format!("Your version of “{line}”"),
        IdeaReason::QuietProduct { angle, .. } => format_angle(*angle, name),
        IdeaReason::Subject { line, angle } => format_brand_angle(*angle, line),
        IdeaReason::Question { text } => format!("Answer “{text}”"),
        IdeaReason::BestPost { line, .. } => format!("Another post like “{line}”"),
    }
}

fn format_gain(percent: i64) -> String {
    match UsualLevel::compare(percent, PART) {
        level if level.is_good() => format!("{} views", level.format_line()),
        _ => "more views than usual".to_string(),
    }
}

fn format_lesson_reason(opening: PostOpening, percent: i64) -> String {
    let gain = format_gain(percent);
    match opening {
        PostOpening::Question => format!("Questions get {gain}"),
        PostOpening::Number => format!("Posts with a number get {gain}"),
        PostOpening::Plain => format!("A simple first line gets {gain}"),
    }
}

fn format_ad_reason(brand: Option<&str>, days: Option<i64>, is_saved: bool) -> String {
    let brand = brand.unwrap_or("This brand");
    match (days, is_saved) {
        (Some(days), false) if days > 1 => {
            format!(
                "{brand} runs this ad for {}",
                format_noun_count(days, "day")
            )
        }
        (_, true) => "You saved this ad".to_string(),
        _ => format!("An ad of {brand}"),
    }
}

fn format_new_reason(launched_at: &str) -> String {
    let day = format_recent_day(launched_at);
    let day = day.map(|day| day.strip_prefix("on ").unwrap_or(&day).to_string());
    match day.as_deref() {
        Some("today") => "New in your shop today".to_string(),
        Some(day) => format!("New in your shop since {day}"),
        None => "New in your shop".to_string(),
    }
}

fn format_last_post(days: i64, is_again: bool) -> String {
    let moment = match days {
        ..=0 => "today".to_string(),
        1 => "yesterday".to_string(),
        2..=13 => format!("{days} days ago"),
        _ => format!("{} weeks ago", days / 7),
    };
    if is_again {
        return format!("Last post {moment}");
    }
    format!("Last post {moment}, with a different idea")
}

pub fn format_idea_reason(reason: &IdeaReason) -> String {
    match reason {
        IdeaReason::Lesson { opening, percent } => format_lesson_reason(*opening, *percent),
        IdeaReason::NewProduct { launched_at } => format_new_reason(launched_at),
        IdeaReason::Ad {
            brand,
            days,
            is_saved,
            ..
        } => format_ad_reason(brand.as_deref(), *days, *is_saved),
        IdeaReason::QuietProduct {
            last_days: Some(days),
            is_again,
            ..
        } => format_last_post(*days, *is_again),
        IdeaReason::QuietProduct {
            place: Some(place), ..
        } => {
            format!(
                "Number {} in your shop, with no post yet",
                format_count(i64::from(*place))
            )
        }
        IdeaReason::QuietProduct { place: None, .. } => "It has no post yet".to_string(),
        IdeaReason::Subject { .. } => "It uses the words of your website".to_string(),
        IdeaReason::Question { .. } => "Buyers ask this on YouTube".to_string(),
        IdeaReason::BestPost {
            percent, posted_at, ..
        } => {
            let month = format_month(posted_at).map(|month| format!(" in {month}"));
            let gain = format_gain(*percent);
            format!("This post got {gain}{}", month.unwrap_or_default())
        }
    }
}

fn find_source(reason: &IdeaReason) -> &'static str {
    match reason {
        IdeaReason::Lesson { .. } | IdeaReason::BestPost { .. } => "your results",
        IdeaReason::NewProduct { .. } | IdeaReason::QuietProduct { .. } => "your shop",
        IdeaReason::Ad { is_saved: true, .. } => "your saved ads",
        IdeaReason::Ad {
            is_market: true, ..
        } => "brands like yours",
        IdeaReason::Ad { .. } => "your competitors",
        IdeaReason::Subject { .. } => "your website",
        IdeaReason::Question { .. } => "questions of buyers",
    }
}

pub fn list_sources<'a>(reasons: impl Iterator<Item = &'a IdeaReason>) -> String {
    let mut names: Vec<&str> = Vec::new();
    for name in reasons.map(find_source) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    match names.as_slice() {
        [] => String::new(),
        [name] => (*name).to_string(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

pub fn format_ideas(count: usize) -> String {
    format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), "idea")
}

pub fn format_card_title(count: usize) -> String {
    format!("kilat has {} for you", format_ideas(count))
}

pub fn format_card_label(count: usize) -> String {
    match count {
        1 => "See the idea".to_string(),
        count => format!("See the {count} ideas"),
    }
}

pub fn format_write_label(count: usize, post_credits: Option<i64>) -> String {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    let label = format!("Write {}", format_noun_count(count, "post"));
    match post_credits {
        Some(credits) => format!("{label}, {}", format_noun_count(credits * count, "credit")),
        None => label,
    }
}

pub fn format_page_detail((shown, found): (usize, usize), page: &IdeaPage) -> &'static str {
    match (page.posts_left, found, shown) {
        (0, _, _) if !page.is_stopped() => "kilat cannot write a new post for you now",
        (_, 0, 0) => "kilat has no ideas for you now",
        (_, _, 0) => "You removed all ideas",
        _ => "Tap one to change it",
    }
}

#[cfg(test)]
#[path = "idea_words_tests.rs"]
mod tests;
