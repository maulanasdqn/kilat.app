use std::cmp::Reverse;
use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::buyer_question::{BuyerQuestion, CommentedVideo, VideoComment};

const LONGEST_QUOTE: usize = 160;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct QuestionPlace {
    pub link: String,
    pub title: String,
    pub channel: String,
    #[serde(default)]
    pub quote: Option<String>,
    pub comments: Vec<String>,
}

fn format_quote(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let has_name = words.iter().any(|word| word.contains('@'));
    let text = words.join(" ");
    let is_short = text.chars().count() <= LONGEST_QUOTE;
    (!has_name && is_short && !text.is_empty()).then_some(text)
}

fn build_place(video: &CommentedVideo, mut comments: Vec<&VideoComment>) -> QuestionPlace {
    comments.sort_by_key(|comment| format_quote(&comment.text).is_none());
    let first = comments.first();
    QuestionPlace {
        link: video.link.clone(),
        title: video.title.clone(),
        channel: video.channel.clone(),
        quote: first.and_then(|comment| format_quote(&comment.text)),
        comments: comments
            .iter()
            .map(|comment| comment.link.clone())
            .collect(),
    }
}

pub(super) fn build_places(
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
        let found = numbered.filter(|(number, _)| fresh.contains(number));
        let found: Vec<&VideoComment> = found.map(|(_, comment)| comment).collect();
        first += video.comments.len();
        if !found.is_empty() {
            places.push(build_place(video, found));
        }
    }
    places.sort_by_key(|place| Reverse(place.comments.len()));
    places
}

impl BuyerQuestion {
    pub fn list_comments(&self) -> impl Iterator<Item = &String> {
        self.places.iter().flat_map(|place| &place.comments)
    }

    #[must_use]
    pub fn remove_lost_comments(mut self, open: &[String]) -> Self {
        for place in &mut self.places {
            let quoted = place.comments.first().cloned();
            place.comments.retain(|link| open.contains(link));
            if place.comments.first() != quoted.as_ref() {
                place.quote = None;
            }
        }
        self.places.retain(|place| !place.comments.is_empty());
        self.places
            .sort_by_key(|place| Reverse(place.comments.len()));
        self
    }
}

#[cfg(test)]
#[path = "question_place_tests.rs"]
mod tests;
