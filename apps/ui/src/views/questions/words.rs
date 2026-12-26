use crate::api::question_types::LookState;
use crate::api::question_types::Question;
use crate::api::question_types::QuestionList;
use crate::api::question_types::QuestionPlace;
use crate::views::dates::format_date;
use crate::views::dates::format_recent_day;
use crate::views::format::format_noun_count;

const SOURCE: &str = "comments under YouTube videos";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookRow {
    pub word: String,
    pub is_running: bool,
    is_silent: bool,
    is_waiting: bool,
    questions: i64,
    videos: i64,
}

impl LookRow {
    fn build(word: &str) -> Self {
        Self {
            word: word.to_string(),
            is_running: false,
            is_silent: false,
            is_waiting: false,
            questions: 0,
            videos: 0,
        }
    }

    pub fn format_state(&self) -> String {
        if self.is_running {
            return "we read it now".to_string();
        }
        match self.questions {
            0 if self.is_silent => "YouTube did not answer".to_string(),
            0 if self.is_waiting => "we read it tomorrow".to_string(),
            0 => "no questions yet".to_string(),
            count => format_noun_count(count, "question"),
        }
    }
}

pub fn format_waiting_questions(count: i64) -> String {
    match count {
        1 => "1 question from a buyer waits for you".to_string(),
        _ => format!("{count} questions from buyers wait for you"),
    }
}

fn format_times(count: i64) -> String {
    match count {
        1 => "one time".to_string(),
        2 => "two times".to_string(),
        _ => format!("{count} times"),
    }
}

impl Question {
    fn count_videos(&self) -> i64 {
        i64::try_from(self.places.len()).unwrap_or_default()
    }

    pub fn format_asks(&self) -> String {
        let videos = format_noun_count(self.count_videos(), "video");
        format!("Asked {}, under {videos}", format_times(self.asks))
    }

    pub fn format_answer(&self) -> String {
        match &self.answer {
            Some(answer) => format!("{} answers it in a video", answer.channel),
            None => "No large channel answers it in these videos".to_string(),
        }
    }

    pub fn format_own_answer(&self) -> Option<String> {
        let day = format_date(&self.post.as_ref()?.created_at)?;
        Some(format!("You answered this on {day}"))
    }
}

impl QuestionPlace {
    pub fn format_count(&self) -> String {
        format_noun_count(
            i64::try_from(self.comments.len()).unwrap_or_default(),
            "time",
        )
    }
}

impl QuestionList {
    fn has_state(&self, state: LookState) -> bool {
        self.topics.iter().any(|topic| topic.state == state)
    }

    fn format_words(&self) -> String {
        let mut words: Vec<&str> = Vec::new();
        for topic in &self.topics {
            if !words.contains(&topic.word.as_str()) {
                words.push(&topic.word);
            }
        }
        words.join(", ")
    }

    pub fn format_source_line(&self) -> String {
        let done = [LookState::Found, LookState::Empty];
        let read = self
            .topics
            .iter()
            .filter(|topic| done.contains(&topic.state));
        let last = read.map(|topic| topic.looked_at.as_str()).max();
        let day = last.and_then(format_recent_day);
        match day {
            Some(day) => format!("Read from public {SOURCE}, {day}"),
            None => format!("Read from public {SOURCE}"),
        }
    }

    fn is_silent(&self) -> bool {
        self.has_state(LookState::Failed)
    }

    fn is_waiting(&self) -> bool {
        self.has_state(LookState::Waiting) && !self.is_silent()
    }

    pub fn find_old_note(&self) -> Option<String> {
        if self.is_waiting() {
            let note = "We look for more questions of your buyers tomorrow";
            return Some(note.to_string());
        }
        if !self.is_silent() {
            return None;
        }
        let day = self.last_seen_at.as_deref().and_then(format_recent_day);
        Some(match day {
            Some(day) if day != "today" => {
                format!(
                    "YouTube did not answer. These questions are from {}",
                    day.trim_start_matches("on ")
                )
            }
            _ => "YouTube did not answer for all of your products. We try again later".to_string(),
        })
    }

    pub fn is_first_look(&self) -> bool {
        let mut topics = self.topics.iter();
        topics.any(|topic| topic.state == LookState::Running && topic.questions == 0)
    }

    pub fn list_look_rows(&self) -> Vec<LookRow> {
        let mut rows: Vec<LookRow> = Vec::new();
        for topic in &self.topics {
            let place = rows.iter().position(|row| row.word == topic.word);
            let place = place.unwrap_or_else(|| {
                rows.push(LookRow::build(&topic.word));
                rows.len() - 1
            });
            if let Some(row) = rows.get_mut(place) {
                row.is_running |= topic.state == LookState::Running;
                row.is_silent |= topic.state == LookState::Failed;
                row.is_waiting |= topic.state == LookState::Waiting;
                row.questions += topic.questions;
                row.videos = row.videos.max(topic.videos);
            }
        }
        rows
    }

    fn format_read_videos(&self) -> Option<String> {
        let videos: i64 = self.list_look_rows().iter().map(|row| row.videos).sum();
        (videos > 0).then(|| format!("We read {}", format_noun_count(videos, "video")))
    }

    fn format_no_match(&self, search: &str) -> (String, String) {
        let title = format!("Nobody asks about \u{201c}{search}\u{201d} yet");
        let advice = if self.wider.is_empty() {
            "Try other words, or look at the ads"
        } else {
            "Shorter words find more"
        };
        let detail = match self.format_read_videos() {
            Some(videos) => format!("{videos}. {advice}"),
            None => advice.to_string(),
        };
        (title, detail)
    }

    pub fn format_empty(&self, search: &str) -> (String, String) {
        let search = search.trim();
        if self.topics.is_empty() {
            let detail = "Then we look for the questions of your buyers";
            return ("Tell us what you sell".to_string(), detail.to_string());
        }
        if self.is_waiting() && self.last_seen_at.is_none() {
            let detail = "We look for the questions of your buyers tomorrow";
            return ("We read enough for today".to_string(), detail.to_string());
        }
        if self.is_silent() && self.last_seen_at.is_none() {
            let detail = "We try again in one hour. You do not have to wait here";
            return ("YouTube did not answer".to_string(), detail.to_string());
        }
        if !search.is_empty() {
            return self.format_no_match(search);
        }
        let title = format!("Nobody asks about {} yet", self.format_words());
        let detail = match self.format_read_videos() {
            Some(videos) => format!("{videos}. We look again tomorrow"),
            None => "We look again tomorrow".to_string(),
        };
        (title, detail)
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
