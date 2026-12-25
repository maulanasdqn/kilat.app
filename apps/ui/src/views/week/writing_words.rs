use crate::api::idea_types::BatchRow;
use crate::api::idea_types::PostBatch;
use crate::api::idea_types::RowState;
use crate::api::plan_types::PlanTime;
use crate::clock::format_clock;
use crate::views::format::format_noun_count;

fn format_posts(count: usize) -> String {
    format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), "post")
}

fn count_failed(batch: &PostBatch) -> usize {
    let rows = batch.rows.iter();
    rows.filter(|row| row.state == RowState::Failed).count()
}

pub fn format_batch_title(batch: &PostBatch) -> String {
    let (ready, count) = (batch.ready, batch.rows.len());
    match (ready, count) {
        (_, 0) => "These posts are not here any more".to_string(),
        (1, 1) => "Your post is ready".to_string(),
        (0, 1) if batch.is_running => "kilat writes your post".to_string(),
        (0, _) if !batch.is_running => "kilat could not write your posts".to_string(),
        _ if ready == count => format!("Your {count} posts are ready"),
        _ => {
            let verb = if ready == 1 { "is" } else { "are" };
            format!("{ready} of {} {verb} ready", format_posts(count))
        }
    }
}

pub fn format_batch_detail(batch: &PostBatch) -> Option<String> {
    let count = batch.rows.len();
    if batch.is_running {
        let end = match (batch.can_mail, count) {
            (true, 1) => "We email you when it is ready".to_string(),
            (true, 2) => "We email you when both are ready".to_string(),
            (true, count) => format!("We email you when all {count} are ready"),
            _ => "Your posts wait for you on Publish".to_string(),
        };
        return Some(format!("You can leave this page. {end}"));
    }
    let has_unread = batch.rows.iter().any(BatchRow::is_unread);
    match count_failed(batch) {
        _ if count == 0 => None,
        0 if !has_unread && count == 1 => Some("It has a day now".to_string()),
        0 if !has_unread => Some("Each one has a day now".to_string()),
        0 if count == 1 => Some("Read it, then choose when it goes out".to_string()),
        0 => Some("Read each one, then choose when it goes out".to_string()),
        1 => Some("You used no credits for the post that did not work".to_string()),
        _ => Some("You used no credits for the posts that did not work".to_string()),
    }
}

fn format_day_time(time: &PlanTime) -> String {
    let day = time.day.split_at_checked(1);
    let day = day.map(|(first, rest)| format!("{}{rest}", first.to_uppercase()));
    format!("{}, {}", day.unwrap_or_default(), format_clock(&time.time))
}

pub fn format_row_line(row: &BatchRow) -> String {
    match row.state {
        RowState::Ready => row.time.as_ref().map(format_day_time).unwrap_or_default(),
        RowState::Writing => "kilat writes it now".to_string(),
        RowState::Next => "Next".to_string(),
        RowState::Failed => {
            let problem = row.problem.clone();
            problem.unwrap_or_else(|| "kilat could not write this post".to_string())
        }
    }
}

pub fn format_read_label(batch: &PostBatch) -> Option<&'static str> {
    let is_one = batch.rows.len() == 1;
    let has_unread = batch.rows.iter().any(BatchRow::is_unread);
    has_unread.then_some(if is_one {
        "Read the post"
    } else {
        "Read the first post"
    })
}

#[cfg(test)]
#[path = "writing_words_tests.rs"]
mod tests;
