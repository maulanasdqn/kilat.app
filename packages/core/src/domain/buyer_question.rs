use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::format_short_text;
use super::source_search::build_search_word;

const ID_SPACE: Uuid = Uuid::from_u128(0x6f1d_2b52_97c4_4b0e_9a53_1f0c_7c25_0001);
const LARGE_CHANNEL: i64 = 100_000;
const LONGEST_QUESTION: usize = 200;
const LOOK_HOURS: i64 = 20;
const RETRY_MINUTES: i64 = 60;
const RUN_MINUTES: i64 = 5;
const LIFE_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QuestionTopic {
    pub word: String,
    pub country: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VideoComment {
    pub link: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommentedVideo {
    pub link: String,
    pub title: String,
    pub about: String,
    pub channel: String,
    pub followers: Option<i64>,
    pub comments: Vec<VideoComment>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct QuestionDraft {
    pub text: String,
    pub comments: Vec<usize>,
    pub videos: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct QuestionPlace {
    pub link: String,
    pub title: String,
    pub channel: String,
    pub comments: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct VideoAnswer {
    pub link: String,
    pub channel: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuyerQuestion {
    pub id: Uuid,
    #[serde(flatten)]
    pub topic: QuestionTopic,
    pub text: String,
    pub places: Vec<QuestionPlace>,
    #[serde(default)]
    pub answer: Option<VideoAnswer>,
    pub seen_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LookState {
    Running,
    Found,
    Empty,
    Failed,
    Waiting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionLook {
    #[serde(flatten)]
    pub topic: QuestionTopic,
    pub state: LookState,
    pub started_at: DateTime<Utc>,
}

pub fn has_question(text: &str) -> bool {
    text.contains(['?', '\u{ff1f}', '\u{61f}'])
}

pub fn find_oldest_question(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::days(LIFE_DAYS)
}

impl QuestionLook {
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        let wait = match self.state {
            LookState::Running => Duration::minutes(RUN_MINUTES),
            LookState::Failed | LookState::Waiting => Duration::minutes(RETRY_MINUTES),
            LookState::Found | LookState::Empty => Duration::hours(LOOK_HOURS),
        };
        now - self.started_at >= wait
    }

    pub fn is_running(&self, now: DateTime<Utc>) -> bool {
        self.state == LookState::Running && !self.is_due(now)
    }
}

impl BuyerQuestion {
    pub fn count_asks(&self) -> usize {
        self.places.iter().map(|place| place.comments.len()).sum()
    }
}

fn build_places(
    comments: &[usize],
    videos: &[CommentedVideo],
    used: &mut HashSet<usize>,
) -> Vec<QuestionPlace> {
    let fresh: HashSet<usize> = comments
        .iter()
        .copied()
        .filter(|number| used.insert(*number))
        .collect();
    let mut first = 1;
    let mut places = Vec::new();
    for video in videos {
        let numbered = (first..).zip(&video.comments);
        let links = numbered.filter(|(number, _)| fresh.contains(number));
        let comments: Vec<String> = links.map(|(_, comment)| comment.link.clone()).collect();
        first += video.comments.len();
        if !comments.is_empty() {
            places.push(QuestionPlace {
                link: video.link.clone(),
                title: video.title.clone(),
                channel: video.channel.clone(),
                comments,
            });
        }
    }
    places
}

fn find_answer(numbers: &[usize], videos: &[CommentedVideo]) -> Option<VideoAnswer> {
    let found = numbers
        .iter()
        .filter_map(|number| videos.get(number.checked_sub(1)?));
    let large = found.filter(|video| video.followers.is_some_and(|count| count >= LARGE_CHANNEL));
    large
        .max_by_key(|video| video.followers)
        .map(|video| VideoAnswer {
            link: video.link.clone(),
            channel: video.channel.clone(),
        })
}

pub fn build_questions(
    topic: &QuestionTopic,
    (drafts, videos): (&[QuestionDraft], &[CommentedVideo]),
    now: DateTime<Utc>,
) -> Vec<BuyerQuestion> {
    let mut used = HashSet::new();
    let mut found: Vec<BuyerQuestion> = Vec::new();
    for draft in drafts {
        let text = format_short_text(&draft.text, LONGEST_QUESTION);
        if !has_question(&text) {
            continue;
        }
        let name = format!(
            "{}|{}|{}",
            topic.country,
            topic.word,
            build_search_word(&text)
        );
        let id = Uuid::new_v5(&ID_SPACE, name.as_bytes());
        let places = build_places(&draft.comments, videos, &mut used);
        if places.is_empty() || found.iter().any(|known| known.id == id) {
            continue;
        }
        found.push(BuyerQuestion {
            id,
            topic: topic.clone(),
            text,
            places,
            answer: find_answer(&draft.videos, videos),
            seen_at: now,
        });
    }
    found
}

pub fn is_same_text(left: &str, right: &str) -> bool {
    build_search_word(left) == build_search_word(right)
}

pub fn sort_questions(questions: &mut Vec<BuyerQuestion>) {
    questions.sort_by(|left, right| {
        let is_answered = left.answer.is_some().cmp(&right.answer.is_some());
        let asks = right.count_asks().cmp(&left.count_asks());
        is_answered.then(asks).then(left.text.cmp(&right.text))
    });
    let mut known = HashSet::new();
    questions.retain(|question| known.insert(build_search_word(&question.text)));
}

#[cfg(test)]
#[path = "buyer_question_tests.rs"]
mod tests;
