use crate::api::question_types::LookState;
use crate::api::question_types::QuestionList;
use crate::views::format::format_noun_count;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookRow {
    pub word: String,
    pub is_running: bool,
    is_silent: bool,
    is_waiting: bool,
    questions: i64,
    pub videos: i64,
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

    pub fn build_running(word: &str) -> Self {
        Self {
            is_running: true,
            ..Self::build(word)
        }
    }

    pub fn format_line(&self) -> String {
        let state = self.format_state();
        if self.word.ends_with(char::is_alphanumeric) {
            return format!("{}, {state}", self.word);
        }
        format!("{} ({state})", self.word)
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

impl QuestionList {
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
}
