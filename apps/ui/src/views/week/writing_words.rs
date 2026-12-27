use crate::api::allowance_types::WriteStop;
use crate::api::idea_types::BatchRow;
use crate::api::idea_types::BatchWait;
use crate::api::idea_types::PostBatch;
use crate::api::idea_types::RowState;
use crate::api::plan_types::PlanTime;
use crate::clock::format_clock;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
use crate::views::week::price_words::format_mixed_posts;

fn format_posts(count: usize) -> String {
    format_noun_count(i64::try_from(count).unwrap_or(i64::MAX), "post")
}

fn count_rows(batch: &PostBatch, state: RowState) -> usize {
    batch.rows.iter().filter(|row| row.state == state).count()
}

pub fn format_batch_title(batch: &PostBatch) -> String {
    let (ready, count) = (batch.ready, batch.rows.len());
    let waiting = count_rows(batch, RowState::Waiting);
    match (ready, count) {
        (_, 0) => "These posts are not here any more".to_string(),
        (1, 1) => "Your post is ready".to_string(),
        (0, 1) if batch.is_running => "kilat writes your post".to_string(),
        (0, _) if !batch.is_running && waiting == count => format_wait_title(waiting),
        (0, _) if !batch.is_running => "kilat could not write your posts".to_string(),
        _ if ready == count => format!("Your {count} posts are ready"),
        _ => {
            let verb = if ready == 1 { "is" } else { "are" };
            format!("{ready} of {} {verb} ready", format_posts(count))
        }
    }
}

fn count_wanted(batch: &PostBatch) -> usize {
    if count_rows(batch, RowState::Waiting) == 0 {
        return batch.rows.len();
    }
    count_rows(batch, RowState::Writing) + count_rows(batch, RowState::Next)
}

pub fn format_batch_detail(batch: &PostBatch) -> Option<String> {
    let count = batch.rows.len();
    if batch.is_running {
        let end = match (batch.can_mail, count_wanted(batch)) {
            (true, 0 | 1) => "We email you when it is ready".to_string(),
            (true, 2) => "We email you when both are ready".to_string(),
            (true, count) => format!("We email you when all {count} are ready"),
            _ => "Your posts wait for you on Publish".to_string(),
        };
        return Some(format!("You can leave this page. {end}"));
    }
    let has_unread = batch.rows.iter().any(BatchRow::is_unread);
    let has_waiting = count_rows(batch, RowState::Waiting) > 0;
    match count_rows(batch, RowState::Failed) {
        _ if count == 0 => None,
        0 if has_waiting && !has_unread => None,
        0 if has_waiting && batch.ready == 1 => {
            Some("Read it, then choose when it goes out".to_string())
        }
        0 if !has_unread && count == 1 => Some("It has a day now".to_string()),
        0 if !has_unread => Some("Each one has a day now".to_string()),
        0 if count == 1 => Some("Read it, then choose when it goes out".to_string()),
        0 => Some("Read each one, then choose when it goes out".to_string()),
        1 => Some("You used no credits for the post that did not work".to_string()),
        _ => Some("You used no credits for the posts that did not work".to_string()),
    }
}

pub fn format_wait_title(count: usize) -> String {
    let verb = if count == 1 { "waits" } else { "wait" };
    format!("{} {verb} for credits", format_posts(count))
}

fn format_next_line(wait: &BatchWait) -> Option<String> {
    if wait.has_open_bill {
        return Some("New credits come after your payment".to_string());
    }
    let day = format_date(wait.opens_at.as_deref()?)?;
    Some(format!("New credits come on {day}"))
}

pub fn format_wait_line(wait: &BatchWait) -> String {
    if wait.open > 0 {
        return format!(
            "You have credits for {} now",
            format_mixed_posts(wait.open, wait.cards)
        );
    }
    let next = format_next_line(wait);
    let used = match (wait.stop, wait.brands) {
        (Some(WriteStop::TrialOver), _) => "Your trial is over".to_string(),
        (Some(WriteStop::PlanOver), _) => "Your plan is over".to_string(),
        _ if next.is_none() => "Your credits are too low for one more post".to_string(),
        (_, 0 | 1) => "You used the credits of this month".to_string(),
        (_, brands) => format!("Your {brands} brands used the credits of this month"),
    };
    let who = wait.owner.as_ref();
    let who = who.map(|owner| format!("{owner} can add credits"));
    let lines = [Some(used), next, who].into_iter().flatten();
    lines.collect::<Vec<String>>().join(". ")
}

pub fn format_write_label(wait: &BatchWait) -> String {
    let credits = format_noun_count(wait.credits, "credit");
    let posts = format_mixed_posts(wait.open, wait.cards);
    format!("Write {posts}, {credits}")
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
        RowState::Waiting => "Waits for credits".to_string(),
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
