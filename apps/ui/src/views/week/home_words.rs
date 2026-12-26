use crate::api::plan_types::PlanTime;
use crate::api::plan_types::PostWeek;
use crate::api::post_types::Post;
use crate::clock::format_clock;
use crate::views::format::format_noun_count;
use crate::views::publish::format_on_day;
use crate::views::publish::join_places;

fn format_posts(count: usize, noun: &str) -> String {
    format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), noun)
}

fn has_out_post(week: &PostWeek) -> bool {
    week.days.iter().any(|day| !day.posted.is_empty())
}

pub fn count_planned(week: &PostWeek) -> usize {
    week.days.iter().map(|day| day.planned.len()).sum()
}

pub fn find_next_post(week: &PostWeek, waiting: &[String]) -> Option<Post> {
    let mut posts = week.days.iter().flat_map(|day| &day.planned);
    let found = posts.find(|post| !post.is_due && !post.is_held() && !waiting.contains(&post.id));
    found.cloned()
}

pub fn format_next_title(time: &PlanTime) -> String {
    format!("Your next post goes out {}", format_on_day(&time.day))
}

pub fn format_next_detail(post: &Post) -> Option<String> {
    let (plan, time) = (post.plan.as_ref()?, post.plan_time.as_ref()?);
    let places = join_places(&plan.places);
    Some(format!("{places}, {}", format_clock(&time.time)))
}

pub fn format_empty_title(week: &PostWeek) -> &'static str {
    if has_out_post(week) {
        "Nothing more goes out this week"
    } else {
        "Nothing goes out this week"
    }
}

pub fn format_more_ideas(week: &PostWeek, ideas: usize) -> String {
    let ideas = format_posts(ideas, "more idea");
    let posts = match (count_planned(week), has_out_post(week)) {
        (1, false) => "This is the only post of your week".to_string(),
        (count, false) => format!("You have {} this week", format_posts(count, "post")),
        (count, true) => format!("You have {} this week", format_posts(count, "more post")),
    };
    format!("{posts}. kilat has {ideas} for you")
}

#[cfg(test)]
#[path = "home_words_tests.rs"]
mod tests;
