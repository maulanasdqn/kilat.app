use crate::api::allowance_types::WriteStop;
use crate::api::weekly_types::FewReason;
use crate::api::weekly_types::WeeklyEnd;
use crate::api::weekly_types::WeeklyPosts;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
use crate::views::publish::format_on_day;

const TODAY: &str = "today";
pub const FIRST_DETAIL: &str = "They are ready each Monday morning. You can stop it with one tap";

pub fn format_posts(count: usize) -> String {
    format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), "post")
}

pub fn format_stop(weekly: &WeeklyPosts) -> Option<&'static str> {
    match weekly.stop? {
        WriteStop::TrialOver => Some("Your trial is over, so kilat makes no posts"),
        WriteStop::PlanOver => Some("Your plan is over, so kilat makes no posts"),
        WriteStop::Credits | WriteStop::Email => None,
    }
}

pub fn format_started(weekly: &WeeklyPosts) -> String {
    let day = format_on_day(&weekly.next.day);
    match weekly.count {
        1 => format!("Started. Your first post is ready {day}"),
        count => format!("Started. Your first {count} posts are ready {day}"),
    }
}

pub fn format_detail(weekly: &WeeklyPosts) -> String {
    if !weekly.is_on {
        return FIRST_DETAIL.to_string();
    }
    if let Some(stop) = format_stop(weekly) {
        return stop.to_string();
    }
    let day = format_on_day(&weekly.next.day);
    format!("The next ones are ready {day}. You can stop it with one tap")
}

pub fn format_limit(count: usize, post_credits: Option<i64>) -> String {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    match post_credits {
        Some(credits) => format!(
            "Never more than {} a week",
            format_noun_count(credits * count, "credit")
        ),
        None => "Never more than this in a week".to_string(),
    }
}

pub fn format_room(count: usize, posts_left: usize) -> Option<String> {
    let has_room = posts_left >= count;
    (!has_room).then(|| match posts_left {
        0 => "You have no credits for a post now. kilat makes them when you have credits again"
            .to_string(),
        left => format!(
            "You have credits for {} now. kilat makes fewer when your credits are low",
            format_posts(left)
        ),
    })
}

pub fn format_credit_day(weekly: &WeeklyPosts) -> Option<String> {
    weekly.post_credits?;
    if weekly.next_credits.has_open_bill {
        return Some("New credits come after your payment".to_string());
    }
    let day = weekly
        .next_credits
        .opens_at
        .as_deref()
        .filter(|_| !weekly.next_credits.can_add)?;
    Some(format!("New credits come on {}", format_date(day)?))
}

pub fn format_few_ideas(count: usize, weekly: &WeeklyPosts) -> Option<String> {
    if weekly.idea_next.ideas >= count {
        return None;
    }
    let line = match weekly.idea_next.ideas {
        0 => "kilat has no ideas for you now".to_string(),
        ideas => format!("kilat has ideas for {} now", format_posts(ideas)),
    };
    let way = if weekly.idea_next.can_follow {
        "Follow a brand to get more"
    } else {
        "You can add your own idea"
    };
    Some(format!("{line}. {way}"))
}

pub fn format_last(last: WeeklyEnd) -> Option<String> {
    let made = match last.made {
        0 => "kilat made no posts this week".to_string(),
        made => format!(
            "kilat made {made} of {} this week",
            format_posts(last.wanted)
        ),
    };
    let reason = match last.reason? {
        FewReason::Waiting => "Your posts from before still wait for you",
        FewReason::Credits => "Your credits were low",
        FewReason::TrialOver => "Your trial is over",
        FewReason::PlanOver => "Your plan is over",
        FewReason::Picture => "Your posts wait for a picture",
        FewReason::Ideas => "It found no other good idea",
    };
    Some(format!("{made}. {reason}"))
}

pub fn format_closed_detail(weekly: &WeeklyPosts) -> String {
    let (count, wanted) = (weekly.clean_posts, weekly.clean_wanted);
    if count >= wanted {
        return format!("You approved {wanted} posts with no change. kilat cannot do this yet");
    }
    format!("Opens after you approve {wanted} posts with no change. You have {count}")
}

pub fn format_start(weekly: &WeeklyPosts) -> &'static str {
    if weekly.next.day == TODAY {
        "Start today"
    } else {
        "Start on Monday"
    }
}

pub fn format_line(weekly: &WeeklyPosts) -> (String, String) {
    if !weekly.is_on {
        let title = "kilat can make your posts each week".to_string();
        return (title, "You read each one before it goes out".to_string());
    }
    let title = format!("kilat makes {} each week", format_posts(weekly.count));
    if let Some(stop) = format_stop(weekly) {
        return (title, stop.to_string());
    }
    let last = weekly.find_last().and_then(format_last);
    let next = format!(
        "The next ones are ready {}",
        format_on_day(&weekly.next.day)
    );
    (title, last.unwrap_or(next))
}

#[cfg(test)]
#[path = "weekly_words_tests.rs"]
mod tests;
