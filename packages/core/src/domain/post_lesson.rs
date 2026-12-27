use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post::PostWords;
use super::post_result::{PostResult, ResultKind};
use super::post_usual::{find_middle, list_period, MIN_POSTS};

const LESSON_DAYS: i64 = 90;
const PART: i64 = 100;
const FINE_PARTS: i64 = 10_000;
const CLEAR_PARTS: i64 = 150;
pub(super) const QUESTION_SIGNS: [char; 4] = ['?', '\u{ff1f}', '\u{bf}', '\u{61f}'];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PostOpening {
    Question,
    Number,
    Plain,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostExample {
    pub words: PostWords,
    pub opening: PostOpening,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct PostLesson {
    pub opening: PostOpening,
    pub is_carousel: bool,
    pub count: usize,
    pub total: usize,
    pub percent: Option<i64>,
    pub example_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PostScore {
    post_id: Uuid,
    opening: PostOpening,
    is_carousel: bool,
    is_picture: bool,
    parts: i64,
}

impl PostWords {
    pub fn find_opening(&self) -> PostOpening {
        let line = if self.first_line.is_empty() {
            &self.text
        } else {
            &self.first_line
        };
        let line = line.lines().next().unwrap_or_default();
        if line.contains(QUESTION_SIGNS) {
            PostOpening::Question
        } else if line.contains(|letter: char| letter.is_numeric()) {
            PostOpening::Number
        } else {
            PostOpening::Plain
        }
    }

    pub fn build_example(&self) -> Option<PostExample> {
        let has_words = !self.is_empty();
        has_words.then(|| PostExample {
            opening: self.find_opening(),
            words: self.clone(),
        })
    }
}

impl PostExample {
    pub fn build_opening(opening: PostOpening) -> Self {
        Self {
            words: PostWords::default(),
            opening,
        }
    }

    pub fn is_match(&self, words: &PostWords) -> bool {
        let is_copy = words.first_line.trim() == self.words.first_line.trim();
        words.find_opening() == self.opening && !is_copy
    }
}

fn find_parts(rows: &[&PostResult], row: &PostResult) -> Option<i64> {
    let views = row.find_count(ResultKind::Views)?;
    let same_place = rows
        .iter()
        .filter(|other| other.posted.place == row.posted.place);
    let counts = same_place.filter_map(|other| other.find_count(ResultKind::Views));
    let counts: Vec<i64> = counts.collect();
    if counts.len() < MIN_POSTS {
        return None;
    }
    let middle = find_middle(counts).filter(|middle| *middle > 0)?;
    Some(views * FINE_PARTS / middle)
}

fn list_scores(rows: &[&PostResult]) -> Vec<PostScore> {
    let mut scores: Vec<PostScore> = Vec::new();
    for row in rows {
        let post = &row.post;
        let is_text = post.words.is_empty() || post.article.is_some();
        if is_text || scores.iter().any(|score| score.post_id == post.id) {
            continue;
        }
        let same_post = rows.iter().filter(|other| other.post.id == post.id);
        let parts = same_post.filter_map(|other| find_parts(rows, other));
        if let Some(parts) = find_middle(parts.collect()) {
            scores.push(PostScore {
                post_id: post.id,
                opening: post.words.find_opening(),
                is_carousel: post.is_carousel(),
                is_picture: post.is_picture(),
                parts,
            });
        }
    }
    scores
}

fn build_lesson(
    opening: PostOpening,
    (own, others): (Vec<PostScore>, Vec<PostScore>),
) -> PostLesson {
    let find_parts = |rows: &[PostScore]| find_middle(rows.iter().map(|row| row.parts).collect());
    let middles = find_parts(&own).zip(find_parts(&others).filter(|parts| *parts > 0));
    let has_both = own.len() >= MIN_POSTS && others.len() >= MIN_POSTS;
    let best = own.iter().max_by_key(|score| score.parts);
    PostLesson {
        opening,
        is_carousel: false,
        count: own.len(),
        total: own.len() + others.len(),
        percent: middles
            .filter(|_| has_both)
            .map(|(own, others)| own * PART / others)
            .filter(|percent| *percent >= CLEAR_PARTS),
        example_id: best.map(|score| score.post_id),
    }
}

fn build_opening_lesson(scores: &[PostScore], opening: PostOpening) -> PostLesson {
    let groups = scores.iter().partition(|score| score.opening == opening);
    build_lesson(opening, groups)
}

fn find_format_lesson(scores: &[PostScore]) -> Option<PostLesson> {
    let posts = scores.iter();
    let posts = posts.filter(|score| score.is_carousel || score.is_picture);
    let groups: (Vec<PostScore>, Vec<PostScore>) = posts.partition(|score| score.is_carousel);
    let best = groups.0.iter().max_by_key(|score| score.parts)?;
    let lesson = PostLesson {
        is_carousel: true,
        ..build_lesson(best.opening, groups)
    };
    lesson.percent.is_some().then_some(lesson)
}

pub fn find_lesson(results: &[PostResult], now: DateTime<Utc>) -> Option<PostLesson> {
    let rows = list_period(results, (now - Duration::days(LESSON_DAYS), now));
    let scores = list_scores(&rows);
    if scores.len() < MIN_POSTS * 2 {
        return None;
    }
    let build = |opening| build_opening_lesson(&scores, opening);
    let wanted = [PostOpening::Question, PostOpening::Number].map(build);
    let plain = build(PostOpening::Plain);
    let all = wanted.iter().chain([&plain]);
    let clear = all.filter(|lesson| lesson.percent.is_some()).cloned();
    let clear = clear.chain(find_format_lesson(&scores));
    let clear = clear.max_by_key(|lesson| lesson.percent);
    clear.or_else(|| wanted.into_iter().min_by_key(|lesson| lesson.count))
}

#[cfg(test)]
#[path = "post_lesson_tests.rs"]
mod tests;
