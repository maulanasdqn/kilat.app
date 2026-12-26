use crate::api::ask_types::AskSide;
use crate::api::ask_types::AskView;
use crate::api::post_types::CreditLine;
use crate::api::post_types::PostRequest;
use crate::views::dates::format_moment;

pub fn format_ask_line(credits: &CreditLine, owner: Option<&str>) -> String {
    let left = match credits.left {
        1 => "1 is left".to_string(),
        left => format!("{left} are left"),
    };
    let line = format!("It needs {} credits, and {left}", credits.post);
    match owner {
        Some(owner) => format!("{line}. The owner is {owner}"),
        None => line,
    }
}

pub fn format_team_ideas(posts: usize) -> String {
    let start = match posts {
        0 | 1 => "Your idea stays here".to_string(),
        posts => format!("Your {posts} ideas stay here"),
    };
    format!("{start}. Only the owner can get more credits")
}

pub fn format_asked_line(view: &AskView) -> Option<String> {
    let moment = format_moment(view.emailed_at.as_deref()?)?;
    Some(match view.asked_by? {
        AskSide::You => format!("You asked the owner {moment}"),
        AskSide::Team => format!("The owner got an email from your team {moment}"),
    })
}

pub fn format_stay_line(view: &AskView, has_idea: bool) -> Option<&'static str> {
    match (has_idea, view.can_answer) {
        (true, true) => Some("Your idea stays here. We email you when you can write the post"),
        (true, false) => Some("Your idea stays here"),
        (false, true) => Some("We email you when you can write posts again"),
        (false, false) => None,
    }
}

pub fn build_ask_message(request: Option<&PostRequest>, link: &str) -> String {
    let idea = request.and_then(|request| request.idea.as_deref());
    let idea = idea.map(str::trim).filter(|idea| !idea.is_empty());
    let start = match idea {
        Some(idea) => format!("I want to write this post in kilat: \"{idea}\"."),
        None => "I want to write posts in kilat.".to_string(),
    };
    format!("{start} We need a plan for it. See the plans: {link}")
}

#[cfg(test)]
#[path = "ask_words_tests.rs"]
mod tests;
