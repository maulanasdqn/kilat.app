use crate::api::answer_news::PastAnswer;
use crate::api::answer_news::PastStep;
use crate::views::yes::words::format_link_end;

const OTHER: &str = "Another person";
const OWNER: &str = "The owner";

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
    let planner = past.row.planner.as_deref().unwrap_or(OWNER);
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

pub fn format_first_note(past: &PastAnswer) -> Option<String> {
    let note = past.row.post.find_wish()?;
    Some(format!("The note: “{note}”"))
}

pub fn find_note_reader(past: &PastAnswer) -> Option<String> {
    let has_note = past.note.as_deref().is_some_and(|note| !note.is_empty());
    let can_send = has_note && past.step != PastStep::Over && !past.row.is_own;
    let person = past.row.answer_to.clone();
    let person = person.or_else(|| past.row.maker.clone());
    person.filter(|_| can_send)
}

pub fn format_sent_note(step: PastStep, reader: &str) -> String {
    let line = format!("Your note is on its way to {reader}");
    if step == PastStep::Given {
        return format!("{line}. It does not stop the post");
    }
    line
}

#[cfg(test)]
#[path = "past_words_tests.rs"]
mod tests;
