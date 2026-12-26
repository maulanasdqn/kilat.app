use crate::api::answer_news::PastAnswer;
use crate::api::answer_news::PastStep;
use crate::views::yes::words::format_link_end;

const OTHER: &str = "Another person";
const MAKER: &str = "The person who made it";

pub fn find_past_title(step: PastStep) -> &'static str {
    match step {
        PastStep::Changes => "This post changes first",
        PastStep::Given => "This post has a yes",
        PastStep::Over => "The day of this post is over",
    }
}

fn format_over(past: &PastAnswer) -> String {
    if past.row.is_yours {
        return "It did not go out. Choose a new day in your week".to_string();
    }
    let planner = past.row.planner.as_deref().unwrap_or(MAKER);
    format!("It did not go out. {planner} can choose a new day. Then we email you again")
}

pub fn format_past_line(past: &PastAnswer) -> String {
    let person = past.person.as_deref().unwrap_or(OTHER);
    match past.step {
        PastStep::Changes => format!(
            "{person} asked for a change before you. We email you when it is ready to read again"
        ),
        PastStep::Given if past.row.post.is_due => format!("{person} said yes before you"),
        PastStep::Given => {
            let end = format_link_end(&past.row);
            format!("{person} said yes before you. {end}")
        }
        PastStep::Over => format_over(past),
    }
}

pub fn format_lost_note(past: &PastAnswer) -> Option<String> {
    let note = past.note.as_deref().filter(|note| !note.is_empty())?;
    Some(format!("We did not send your note: “{note}”"))
}

#[cfg(test)]
#[path = "past_words_tests.rs"]
mod tests;
