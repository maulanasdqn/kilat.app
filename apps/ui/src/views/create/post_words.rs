use crate::api::post_types::Allowance;
use crate::api::post_types::CreditLine;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::api::post_types::WriteStop;
use crate::api::write_kind::WriteKind;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
use crate::views::plan::format_credits_left;
use crate::views::plan::format_missing_credits;
use crate::views::publish::find_stock_line;
use crate::views::publish::format_plan_line;

pub fn format_claim_count(count: usize) -> String {
    match count {
        1 => "One sentence needs you".to_string(),
        count => format!("{count} sentences need you"),
    }
}

pub fn format_other_sentences(post: &Post) -> Option<String> {
    let others = post.sentence_count.saturating_sub(post.claims.len());
    match others {
        0 => None,
        1 => Some("The other sentence matches your site".to_string()),
        others => Some(format!("The other {others} sentences match your site")),
    }
}

pub fn format_used_day(post: &Post) -> Option<String> {
    let posted = post.posted.iter().map(|row| row.posted_at.as_str()).max();
    let day = format_date(posted.or(post.used_at.as_deref())?)?;
    Some(format!("You used it on {day}"))
}

pub const READY: &str = "Ready to use";

fn format_ready(post: &Post) -> String {
    match &post.moved {
        Some(work) => format!("{}, ready to use", work.kind.get_name()),
        None => READY.to_string(),
    }
}

pub fn format_post_state(post: &Post) -> String {
    if let Some(line) = find_stock_line(post).filter(|_| post.claims.is_empty()) {
        return line;
    }
    match post.state {
        PostState::Writing => "kilat writes it now".to_string(),
        PostState::Failed if post.product.is_sold_out => "Sold out in your shop".to_string(),
        PostState::Failed => "kilat could not write it".to_string(),
        PostState::Ready if !post.claims.is_empty() => format_claim_count(post.claims.len()),
        PostState::Ready if post.is_making_cards() => CARDS_WAIT.to_string(),
        PostState::Ready if post.has_video_claim() => "Your video needs you".to_string(),
        PostState::Ready => format_plan_line(post)
            .or_else(|| format_used_day(post))
            .unwrap_or_else(|| format_ready(post)),
    }
}

const CARDS_WAIT: &str = "kilat makes your carousel";
const NEW_POST: &str = "Your new post";

pub fn format_post_title(post: &Post) -> String {
    let names = [
        Some(&post.words.first_line),
        post.article.theme.as_ref(),
        post.article.idea.as_ref(),
        Some(&post.product.title),
    ];
    let mut names = names.into_iter().flatten();
    let found = names.find(|name| !name.trim().is_empty());
    found.map_or_else(|| NEW_POST.to_string(), String::clone)
}

pub fn format_allowance(allowance: &Allowance) -> String {
    let count = allowance.posts_left;
    let posts = format_noun_count(count, "post");
    if count > 0 && allowance.is_closed {
        let verb = if count == 1 { "stays" } else { "stay" };
        return format!("kilat cannot write new posts now. Your {posts} {verb} yours");
    }
    if let Some(credits) = &allowance.credits {
        return format_credits_left(credits.left, count);
    }
    if count > 0 {
        return format!("{posts} left this month");
    }
    let day = format_date(&format!("{}T12:00:00Z", allowance.opens_on));
    let day = day.unwrap_or_else(|| "the first day of next month".to_string());
    format!("No posts are left this month. New posts start on {day}")
}

pub fn format_write_stop(credits: &CreditLine) -> Option<String> {
    let title = match credits.stop? {
        WriteStop::TrialOver => "Your trial ended".to_string(),
        WriteStop::PlanOver => "Your plan ended".to_string(),
        WriteStop::Email => "Confirm your email to write more posts".to_string(),
        WriteStop::Credits => format_missing_credits(credits.post, credits.left),
    };
    Some(title)
}

pub fn format_no_cost(allowance: Option<&Allowance>, kind: WriteKind) -> String {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    credits.map_or_else(
        || "This post does not count".to_string(),
        |credits| {
            let count = format_noun_count(credits.get_price(kind), "credit");
            format!("You got your {count} back")
        },
    )
}

pub fn format_kind_label(
    label: &str,
    (allowance, kind): (Option<&Allowance>, WriteKind),
) -> String {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    let Some(credits) = credits else {
        return label.to_string();
    };
    let price = format_noun_count(credits.get_price(kind), "credit");
    format!("{label}, {price}")
}

pub fn format_priced_label(label: &str, allowance: Option<&Allowance>) -> String {
    format_kind_label(label, (allowance, WriteKind::Post))
}

#[cfg(test)]
#[path = "post_words_tests.rs"]
mod tests;
