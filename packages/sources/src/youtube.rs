use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use kilat_core::domain::buyer_question::{CommentedVideo, QuestionTopic, VideoComment};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use kilat_core::domain::question_port::CommentReader;
use serde::de::DeserializeOwned;

use crate::youtube_answer::{Channel, FoundComment, FoundVideo, ItemList, Thread, Video};

pub const YOUTUBE_URL: &str = "https://www.googleapis.com/youtube/v3";
const WATCH_URL: &str = "https://www.youtube.com/watch?v=";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const MOST_VIDEOS: &str = "15";
const MOST_COMMENTS: &str = "100";
const MOST_IDS: usize = 50;
const COMMENT_PART: &str = "&lc=";
const YEAR_DAYS: i64 = 365;

pub struct YoutubeReader {
    http: reqwest::Client,
    base_url: String,
    api_key: String,
}

fn build_error(reason: &str) -> DomainError {
    DomainError::Upstream(format!("YouTube did not answer: {reason}"))
}

fn build_video_link(id: &str) -> String {
    format!("{WATCH_URL}{id}")
}

fn find_comment_id(link: &str) -> Option<&str> {
    link.split_once(COMMENT_PART).map(|(_, id)| id)
}

fn build_comment(video_id: &str, thread: Thread) -> VideoComment {
    let comment = thread.snippet.comment;
    VideoComment {
        link: format!("{}{COMMENT_PART}{}", build_video_link(video_id), comment.id),
        text: comment.snippet.text,
    }
}

pub fn build_search_start(now: DateTime<Utc>) -> String {
    let start = now - chrono::Duration::days(YEAR_DAYS);
    start.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

impl YoutubeReader {
    pub fn new(base_url: String, api_key: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
            api_key,
        }
    }

    async fn load_items<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<Vec<T>> {
        let request = self.http.get(format!("{}/{path}", self.base_url));
        let request = request.header("x-goog-api-key", &self.api_key).query(query);
        let answer = request.timeout(REQUEST_TIMEOUT).send().await;
        let answer = answer.map_err(|error| build_error(&error.without_url().to_string()))?;
        let status = answer.status();
        if !status.is_success() {
            return Err(build_error(status.as_str()));
        }
        let list: ItemList<T> = answer
            .json()
            .await
            .map_err(|error| build_error(&error.without_url().to_string()))?;
        Ok(list.items)
    }

    async fn load_videos(&self, topic: &QuestionTopic) -> Result<Vec<Video>> {
        let start = build_search_start(Utc::now());
        let query = [
            ("part", "id"),
            ("type", "video"),
            ("q", &topic.word),
            ("regionCode", &topic.country),
            ("publishedAfter", &start),
            ("maxResults", MOST_VIDEOS),
        ];
        let found: Vec<FoundVideo> = self.load_items("search", &query).await?;
        let ids: Vec<String> = found.into_iter().map(|video| video.id.video_id).collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let query = [("part", "snippet"), ("id", &ids.join(","))];
        self.load_items("videos", &query).await
    }

    async fn load_followers(&self, videos: &[Video]) -> Result<HashMap<String, i64>> {
        let mut ids: Vec<&str> = videos
            .iter()
            .map(|video| video.snippet.channel_id.as_str())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let query = [("part", "statistics"), ("id", &ids.join(","))];
        let channels: Vec<Channel> = self.load_items("channels", &query).await?;
        let counts = channels.into_iter().filter_map(|channel| {
            let followers = channel.statistics.followers?.parse().ok()?;
            Some((channel.id, followers))
        });
        Ok(counts.collect())
    }

    async fn load_comments(&self, video_id: &str) -> Result<Vec<VideoComment>> {
        let query = [
            ("part", "snippet"),
            ("videoId", video_id),
            ("maxResults", MOST_COMMENTS),
            ("order", "relevance"),
            ("textFormat", "plainText"),
        ];
        let threads: Vec<Thread> = self.load_items("commentThreads", &query).await?;
        let comments = threads.into_iter();
        Ok(comments
            .map(|thread| build_comment(video_id, thread))
            .collect())
    }
}

#[async_trait]
impl CommentReader for YoutubeReader {
    async fn read_comments(&self, topic: &QuestionTopic) -> Result<Vec<CommentedVideo>> {
        let videos = self.load_videos(topic).await?;
        if videos.is_empty() {
            return Ok(Vec::new());
        }
        let followers = self.load_followers(&videos).await?;
        let mut found = Vec::new();
        let mut problem = None;
        for Video { id, snippet } in videos {
            let comments = match self.load_comments(&id).await {
                Ok(comments) => comments,
                Err(error) => {
                    tracing::info!(video_id = id, %error, "A video gave no comments.");
                    problem = Some(error);
                    continue;
                }
            };
            found.push(CommentedVideo {
                link: build_video_link(&id),
                comments,
                title: snippet.title,
                about: snippet.description,
                followers: followers.get(&snippet.channel_id).copied(),
                channel: snippet.channel_title,
            });
        }
        match problem {
            Some(error) if found.is_empty() => Err(error),
            _ => Ok(found),
        }
    }

    async fn list_open_comments(&self, links: &[String]) -> Result<Vec<String>> {
        let mut open = Vec::new();
        for group in links.chunks(MOST_IDS) {
            let ids = group.iter().filter_map(|link| find_comment_id(link));
            let ids: Vec<&str> = ids.collect();
            let query = [("part", "id"), ("id", &ids.join(","))];
            let found: Vec<FoundComment> = self.load_items("comments", &query).await?;
            let is_open = |link: &&String| {
                let id = find_comment_id(link);
                found.iter().any(|comment| Some(comment.id.as_str()) == id)
            };
            open.extend(group.iter().filter(is_open).cloned());
        }
        Ok(open)
    }
}
