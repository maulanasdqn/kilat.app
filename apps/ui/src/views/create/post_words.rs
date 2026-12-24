use crate::api::post_types::Allowance;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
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
        1 => Some("The other sentence matches your shop".to_string()),
        others => Some(format!("The other {others} sentences match your shop")),
    }
}

pub fn format_used_day(post: &Post) -> Option<String> {
    let day = format_date(post.used_at.as_deref()?)?;
    Some(format!("You used it on {day}"))
}

pub fn format_post_state(post: &Post) -> String {
    match post.state {
        PostState::Writing => "kilat writes it now".to_string(),
        PostState::Failed => "kilat could not write it".to_string(),
        PostState::Ready if !post.claims.is_empty() => format_claim_count(post.claims.len()),
        PostState::Ready => format_plan_line(post)
            .or_else(|| format_used_day(post))
            .unwrap_or_else(|| "Ready to use".to_string()),
    }
}

pub fn format_post_title(post: &Post) -> String {
    if post.words.is_empty() {
        return post.product.title.clone();
    }
    post.words.first_line.clone()
}

pub fn format_allowance(allowance: &Allowance) -> String {
    let count = allowance.posts_left;
    if count > 0 && allowance.is_closed {
        let posts = format_noun_count(count, "post");
        let verb = if count == 1 { "stays" } else { "stay" };
        return format!("kilat cannot write new posts now. Your {posts} {verb} yours");
    }
    if count > 0 {
        return format!("{} left this month", format_noun_count(count, "post"));
    }
    let day = format_date(&format!("{}T12:00:00Z", allowance.opens_on));
    let day = day.unwrap_or_else(|| "the first day of next month".to_string());
    format!("No posts are left this month. New posts start on {day}")
}

#[cfg(test)]
#[path = "post_words_tests.rs"]
mod tests;
