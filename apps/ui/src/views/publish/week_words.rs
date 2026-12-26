use crate::api::plan_types::PlanDay;
use crate::api::plan_types::PostWeek;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;

fn count_out_posts<'a>(days: impl Iterator<Item = &'a PlanDay>) -> i64 {
    let rows = days.flat_map(|day| &day.posted);
    let mut ids: Vec<&str> = rows.map(|row| row.post.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    i64::try_from(ids.len()).unwrap_or(i64::MAX)
}

fn format_out_week(week: &PostWeek) -> Option<String> {
    let today = week.days.iter().filter(|day| day.date == week.today);
    let (count, span) = match count_out_posts(today) {
        0 => (count_out_posts(week.days.iter()), "this week"),
        count => (count, "today"),
    };
    (count > 0).then(|| format!("{} went out {span}", format_noun_count(count, "post")))
}

pub fn format_week_title(week: &PostWeek, place: i32) -> String {
    let planned: usize = week.days.iter().map(|day| day.planned.len()).sum();
    if place < 0 {
        return match count_out_posts(week.days.iter()) {
            0 => "Nothing went out".to_string(),
            count => format!("{} went out", format_noun_count(count, "post")),
        };
    }
    let due = if place == 0 {
        week.due.len() + week.missed.len()
    } else {
        0
    };
    let span = if place == 0 { " this week" } else { "" };
    let build_count = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    match planned + due {
        1 if due == 1 => "1 post waits for you".to_string(),
        count if count == due && due > 0 => format!("{due} posts wait for you"),
        0 => {
            let out = format_out_week(week).filter(|_| place == 0);
            let empty = match place {
                0 => "Your week is empty",
                _ => "Nothing planned",
            };
            out.unwrap_or_else(|| empty.to_string())
        }
        count => format!("{}{span}", format_noun_count(build_count(count), "post")),
    }
}

pub fn format_week_span(week: &PostWeek) -> Option<String> {
    let (first, last) = (week.days.first()?, week.days.last()?);
    Some(format!(
        "{} to {}",
        format_date(&first.date)?,
        format_date(&last.date)?
    ))
}
