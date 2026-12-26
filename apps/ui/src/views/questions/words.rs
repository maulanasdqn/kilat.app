use crate::api::question_types::LookState;
use crate::api::question_types::Question;
use crate::api::question_types::QuestionList;
use crate::views::dates::format_date;
use crate::views::dates::format_recent_day;
use crate::views::format::format_noun_count;

const SOURCE: &str = "comments under YouTube videos";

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

    pub fn find_old_note(&self) -> Option<&'static str> {
        let is_old = self.has_state(LookState::Failed) || self.has_state(LookState::Waiting);
        is_old.then_some("YouTube did not answer for all of your products. We try again later")
    }

    pub fn format_empty(&self, search: &str) -> (String, &'static str) {
        let words = self.format_words();
        if !search.trim().is_empty() {
            let title = format!("No question fits \u{201c}{}\u{201d}", search.trim());
            return (title, "Try one word, or delete your search");
        }
        if self.topics.is_empty() {
            let title = "Tell us what you sell".to_string();
            return (title, "Then we look for the questions of your buyers");
        }
        if self.has_state(LookState::Failed) || self.has_state(LookState::Waiting) {
            let title = "YouTube did not answer".to_string();
            return (
                title,
                "We try again in one hour. You do not have to wait here",
            );
        }
        let title = format!("No questions about {words} now");
        (
            title,
            "Nobody asks about it under the videos that we read. We look again tomorrow",
        )
    }

    pub fn format_looking(&self) -> String {
        format!("We look for questions about {}", self.format_words())
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
