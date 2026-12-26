use crate::api::question_types::LookState;
use crate::api::question_types::OwnLook;
use crate::api::question_types::QuestionList;
use crate::views::format::format_noun_count;

fn build_word(text: &str) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    words.to_lowercase()
}

pub fn format_look_action(credits: Option<i64>) -> String {
    match credits {
        Some(credits) => {
            let price = format_noun_count(credits, "credit");
            format!("Look for it on YouTube, {price}")
        }
        None => "Look for it on YouTube".to_string(),
    }
}

pub fn format_look_price(credits: Option<i64>) -> String {
    let work = "We read the comments under YouTube videos";
    match credits {
        Some(credits) => {
            let price = format_noun_count(credits, "credit");
            format!("{work} for {price}. You pay nothing when we find no question")
        }
        None => work.to_string(),
    }
}

impl QuestionList {
    pub fn find_own(&self, search: &str) -> Option<&OwnLook> {
        let word = build_word(search);
        self.own.iter().find(|look| build_word(&look.text) == word)
    }
}

impl OwnLook {
    pub fn is_running(&self) -> bool {
        self.state == LookState::Running
    }

    pub fn format_state(&self) -> String {
        match self.state {
            LookState::Running => "We read it now".to_string(),
            LookState::Failed => "YouTube did not answer".to_string(),
            LookState::Waiting => "Ask it again tomorrow".to_string(),
            LookState::Found | LookState::Empty => match self.questions {
                0 => "No questions".to_string(),
                count => format_noun_count(count, "question"),
            },
        }
    }

    pub fn format_empty(&self, credits: Option<i64>) -> (String, String) {
        let (title, line) = match self.state {
            LookState::Failed => (
                "YouTube did not answer".to_string(),
                "Ask it again in one hour".to_string(),
            ),
            LookState::Waiting => (
                "We read enough for today".to_string(),
                "Ask it again tomorrow".to_string(),
            ),
            LookState::Running | LookState::Found | LookState::Empty => {
                let title = format!("We found no question about \u{201c}{}\u{201d}", self.text);
                let line = match self.videos {
                    0 => "YouTube has no open comments about it".to_string(),
                    videos => format!("We read {}", format_noun_count(videos, "video")),
                };
                (title, line)
            }
        };
        let detail = match credits {
            Some(_) => format!("{line}. You pay no credits for this"),
            None => line,
        };
        (title, detail)
    }
}

#[cfg(test)]
#[path = "own_words_tests.rs"]
mod tests;
