use crate::api::allowance_types::WriteStop;
use crate::api::credit_types::WorkCredits;
use crate::api::credit_types::WorkKind;
use crate::api::idea_types::IdeaPage;
use crate::api::idea_types::IdeaWait;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
use crate::views::week::idea_words::format_ideas;
use crate::views::week::price_words::count_cards;
use crate::views::week::price_words::format_mixed_posts;

pub const CONFIRM: &str = "Confirm your email to write more posts";

fn format_waiting(count: usize) -> String {
    let verb = if count == 1 { "waits" } else { "wait" };
    match count {
        0 => "New posts wait".to_string(),
        count => format!("{} {verb}", format_ideas(count)),
    }
}

pub fn format_wait_title(count: usize, wait: &IdeaWait) -> String {
    let start = format_waiting(count);
    match wait.stop {
        Some(WriteStop::Email) => format!("{start} for you"),
        Some(_) => format!("{start} for new credits"),
        None => format!("{start} for next month"),
    }
}

fn format_work(row: &WorkCredits) -> Option<String> {
    let noun = match row.work {
        WorkKind::Post => "post",
        WorkKind::Video => "video",
        WorkKind::Carousel => "carousel",
        WorkKind::Article => "article",
        WorkKind::Email | WorkKind::Look => return None,
    };
    Some(format_noun_count(row.count, noun))
}

fn format_made_line(work: &[WorkCredits]) -> Option<String> {
    let names: Vec<String> = work.iter().filter_map(format_work).collect();
    let names = match names.as_slice() {
        [] => return None,
        [name] => name.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    };
    let credits = work.iter().map(|row| row.credits).sum();
    let credits = format_noun_count(credits, "credit");
    Some(format!("You made {names} with {credits}"))
}

fn format_next_line(wait: &IdeaWait) -> Option<String> {
    if wait.has_open_bill {
        return Some("New credits come after your payment".to_string());
    }
    let day = format_date(wait.opens_at.as_deref()?)?;
    Some(format!("New credits come on {day}"))
}

pub fn format_wait_line(wait: &IdeaWait) -> String {
    let lines = match wait.stop {
        Some(WriteStop::Email) => vec![Some(CONFIRM.to_string())],
        Some(_) => vec![format_made_line(&wait.work), format_next_line(wait)],
        None => {
            let day = wait.opens_at.as_deref().and_then(format_date);
            let next = day.map(|day| format!("New posts start on {day}"));
            vec![Some("No posts are left this month".to_string()), next]
        }
    };
    let lines: Vec<String> = lines.into_iter().flatten().collect();
    lines.join(". ")
}

pub fn format_split_title(page: &IdeaPage, open: &[bool]) -> String {
    let left = i64::try_from(page.posts_left).unwrap_or(i64::MAX);
    let posts = format_mixed_posts(open.len(), count_cards(open));
    if page.needs_email {
        return format!("You can write {posts} now");
    }
    match page.post_credits {
        Some(_) => format!("You have credits for {posts}"),
        None => format!(
            "You can write {} this month",
            format_noun_count(left, "more post")
        ),
    }
}

pub fn format_split_line(count: usize, page: &IdeaPage) -> String {
    let (ideas, verb) = match count {
        1 => ("next idea".to_string(), "waits"),
        count => (format!("next {}", format_ideas(count)), "wait"),
    };
    if page.needs_email {
        return format!("Confirm your email to write the {ideas}");
    }
    let day = page.wait.opens_at.as_deref().and_then(format_date);
    match day.filter(|_| !page.wait.has_open_bill) {
        Some(day) => format!("The {ideas} {verb} until {day}"),
        None => format!("The {ideas} {verb} for new credits"),
    }
}

pub fn format_all_label(count: usize) -> String {
    match count {
        2 => "Get credits for both".to_string(),
        count => format!("Get credits for all {count}"),
    }
}

#[cfg(test)]
#[path = "wait_words_tests.rs"]
mod tests;
