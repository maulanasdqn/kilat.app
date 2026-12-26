use crate::api::move_types::MoveView;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::paged_list::encode_query_value;
use crate::views::publish::format_next_post;

const CLIP_NOUN: &str = "photo or clip";
const SUBJECT: &str = "Something is missing after the move";

pub type MoveRow = (&'static str, String);

fn format_pair(before: i64, after: i64) -> String {
    format!("{} of {}", format_count(after), format_count(before))
}

pub fn format_detail(has_bill: bool) -> &'static str {
    if has_bill {
        "Zonehook is now kilat. Your email, your plan and your next bill stay the same."
    } else {
        "Zonehook is now kilat. Your email stays the same."
    }
}

pub fn list_move_rows(view: &MoveView) -> Vec<MoveRow> {
    let (before, after) = (view.before, view.after);
    let times = if before.planned_posts > 0 && before.planned_posts == after.planned_posts {
        ", same times"
    } else {
        ""
    };
    let planned = format_pair(before.planned_posts, after.planned_posts);
    let credits = if before.credits == after.credits {
        format_count(after.credits)
    } else {
        format_pair(before.credits, after.credits)
    };
    let rows = [
        (
            before.drafts,
            "Drafts",
            format_pair(before.drafts, after.drafts),
        ),
        (
            before.planned_posts,
            "Planned posts",
            format!("{planned}{times}"),
        ),
        (
            before.files,
            "Photos and clips",
            format_pair(before.files, after.files),
        ),
        (before.credits, "Credits", credits),
    ];
    let rows = rows.into_iter().filter(|(count, ..)| *count > 0);
    rows.map(|(_, name, value)| (name, value)).collect()
}

pub fn format_lost_work(view: &MoveView) -> Option<String> {
    let (before, after) = (view.before, view.after);
    let counts = [
        (before.drafts - after.drafts, "draft"),
        (before.planned_posts - after.planned_posts, "planned post"),
        (before.files - after.files, CLIP_NOUN),
    ];
    let lost = counts.into_iter().filter(|(count, _)| *count > 0);
    let lost: Vec<(i64, &str)> = lost.collect();
    let count: i64 = lost.iter().map(|(count, _)| count).sum();
    let words = lost.into_iter().map(|(count, noun)| match (count, noun) {
        (1, _) => format!("1 {noun}"),
        (_, CLIP_NOUN) => format!("{} photos and clips", format_count(count)),
        _ => format_noun_count(count, noun),
    });
    let words: Vec<String> = words.collect();
    let them = if count == 1 { "it" } else { "them" };
    let words = words.join(", ");
    (count > 0).then(|| format!("Not here yet: {words}. We look for {them} in Zonehook"))
}

pub fn format_undated(count: i64) -> Option<String> {
    match count {
        0 => None,
        1 => Some("1 draft had a date and no approval. It has no date now".to_string()),
        count => Some(format!(
            "{} drafts had a date and no approval. They have no date now",
            format_count(count)
        )),
    }
}

pub fn find_undated(view: &MoveView) -> Option<String> {
    view.undated_draft
        .clone()
        .filter(|_| view.undated_drafts == 1)
}

pub fn find_draft_link(count: i64) -> Option<&'static str> {
    match count {
        0 => None,
        1 => Some("Your draft is in Your posts"),
        _ => Some("Your drafts are in Your posts"),
    }
}

pub fn format_new_way(view: &MoveView) -> String {
    let next = view.next_post.as_ref().and_then(format_next_post);
    next.unwrap_or_else(|| {
        "Plan a post. At its time we show you the words and the photo".to_string()
    })
}

pub fn build_mail_link(view: &MoveView) -> Option<String> {
    let address = view.support_email.as_ref()?;
    let rows = list_move_rows(view).into_iter();
    let rows: Vec<String> = rows
        .map(|(name, value)| format!("{name}: {value}"))
        .collect();
    let body = format!("What is missing:\n\n\n{}", rows.join("\n"));
    let (subject, body) = (encode_query_value(SUBJECT), encode_query_value(&body));
    Some(format!("mailto:{address}?subject={subject}&body={body}"))
}

#[cfg(test)]
#[path = "move_words_tests.rs"]
mod tests;
