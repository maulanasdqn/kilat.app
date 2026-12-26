use chrono::{DateTime, Duration, Utc};

use super::post::Post;
use super::post_plan::{PostPlace, PostPlan, PostedPlace};

const LINE_BYTES: usize = 73;
const STAMP: &str = "%Y%m%dT%H%M%SZ";
const POST_MINUTES: i64 = 15;

pub fn join_place_names(places: &[PostPlace]) -> String {
    let names: Vec<&str> = places.iter().map(|place| place.get_name()).collect();
    match names.split_last() {
        Some((last, first)) if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.join(""),
    }
}

fn encode_text(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace(';', "\\;");
    text.replace(',', "\\,").replace('\n', "\\n")
}

fn fold_line(line: &str) -> String {
    let mut folded = String::new();
    let mut length = 0;
    for letter in line.chars() {
        if length + letter.len_utf8() > LINE_BYTES {
            folded.push_str("\r\n ");
            length = 0;
        }
        length += letter.len_utf8();
        folded.push(letter);
    }
    folded + "\r\n"
}

pub fn build_calendar(post: &Post, (plan, link): (&PostPlan, &str), now: DateTime<Utc>) -> String {
    let title = format!("Post on {}", join_place_names(&plan.list_hand_places()));
    let first_line = post.get_title();
    let end = plan.goes_out_at + Duration::minutes(POST_MINUTES);
    let lines = [
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//kilat//posts//EN".to_string(),
        "METHOD:PUBLISH".to_string(),
        "BEGIN:VEVENT".to_string(),
        format!("UID:{}@kilat.app", post.id),
        format!("DTSTAMP:{}", now.format(STAMP)),
        format!("SEQUENCE:{}", now.timestamp()),
        format!("DTSTART:{}", plan.goes_out_at.format(STAMP)),
        format!("DTEND:{}", end.format(STAMP)),
        format!("SUMMARY:{}", encode_text(&title)),
        format!(
            "DESCRIPTION:{}",
            encode_text(&format!("{first_line}\n{link}"))
        ),
        format!("URL:{link}"),
        "BEGIN:VALARM".to_string(),
        "ACTION:DISPLAY".to_string(),
        "TRIGGER:PT0S".to_string(),
        format!("DESCRIPTION:{}", encode_text(&title)),
        "END:VALARM".to_string(),
        "END:VEVENT".to_string(),
        "END:VCALENDAR".to_string(),
    ];
    lines.iter().map(|line| fold_line(line)).collect()
}

impl Post {
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        let plan = self.plan.as_ref();
        let is_time = plan.is_some_and(|plan| plan.goes_out_at <= now);
        let has_problem = self.find_send_problem().is_some();
        let is_open = !self.is_held();
        is_time
            && is_open
            && (has_problem || self.has_open_claim() || !self.list_hand_places().is_empty())
    }

    pub fn find_last_places(&self) -> Option<(DateTime<Utc>, Vec<PostPlace>)> {
        let posted = self.posted.iter().map(|posted| posted.posted_at).max();
        let moment = self.plan.as_ref().map(|plan| plan.goes_out_at).or(posted)?;
        let planned = self.plan.iter().flat_map(|plan| plan.places.clone());
        let posted = self.posted.iter().map(|posted| posted.place);
        let mut places: Vec<PostPlace> = planned.chain(posted).collect();
        places.sort_unstable();
        places.dedup();
        Some((moment, places))
    }

    #[must_use]
    pub fn build_posted(self, place: PostPlace, now: DateTime<Utc>) -> Self {
        let mut posted = self.posted.clone();
        posted.push(PostedPlace {
            from_plan: self.plan.as_ref().map(PostPlan::build_old),
            ..PostedPlace::new(place, now)
        });
        let plan = self.plan.clone().map(|mut plan| {
            plan.places.retain(|planned| *planned != place);
            plan.auto_places.retain(|planned| *planned != place);
            plan
        });
        Self {
            plan: plan.filter(|plan| !plan.places.is_empty()),
            posted,
            used_at: Some(now),
            ..self
        }
    }
}

#[cfg(test)]
#[path = "post_calendar_tests.rs"]
mod tests;
