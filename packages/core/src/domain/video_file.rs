use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::file_brand::FileBrand;
use super::scene::{Scene, SceneVideo};

pub const MAX_FILE_TRIES: i64 = 3;
const LATE_MINUTES: i64 = 7;
const READ_SECONDS: i64 = 30;
const FIRST_GUESS_SECONDS: i64 = 60;
const SLOW_TIMES: i64 = 3;
const SHORTEST_GUESS_SECONDS: i64 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileState {
    Waiting,
    Running,
    Ready,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoFile {
    pub id: Uuid,
    pub state: FileState,
    pub scenes: Vec<Scene>,
    pub key: Option<String>,
    pub person_id: Option<Uuid>,
    pub problem: Option<String>,
    #[serde(default)]
    pub tries: i64,
    pub asked_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub is_seen: bool,
    #[serde(default)]
    pub brand: Option<FileBrand>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OwnedFile {
    pub workspace_id: Uuid,
    pub post_id: Uuid,
    pub file: VideoFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileEnd {
    pub id: Uuid,
    pub state: FileState,
    pub key: Option<String>,
    pub problem: Option<String>,
    pub ended_at: DateTime<Utc>,
}

pub fn find_late_start(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::minutes(LATE_MINUTES)
}

pub fn find_tell_time(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::seconds(READ_SECONDS)
}

fn has_same_scenes(old: &[Scene], new: &[Scene]) -> bool {
    let list = |scenes: &[Scene]| -> Vec<(String, Option<String>)> {
        let rows = scenes.iter();
        rows.map(|scene| (scene.words.clone(), scene.image_key.clone()))
            .collect()
    };
    list(old) == list(new)
}

impl VideoFile {
    pub fn build(video: &SceneVideo, person_id: Option<Uuid>) -> Self {
        Self {
            id: Uuid::new_v4(),
            state: FileState::Waiting,
            scenes: video.scenes.clone(),
            key: video.file.as_ref().and_then(|file| file.key.clone()),
            person_id,
            problem: None,
            tries: 0,
            asked_at: Utc::now(),
            started_at: None,
            ended_at: None,
            is_seen: false,
            brand: None,
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self.state, FileState::Waiting | FileState::Running)
    }

    pub fn build_end(&self, result: Result<String, String>) -> FileEnd {
        let (state, key, problem) = match result {
            Ok(key) => (FileState::Ready, Some(key), None),
            Err(problem) => (FileState::Failed, self.key.clone(), Some(problem)),
        };
        FileEnd {
            id: self.id,
            state,
            key,
            problem,
            ended_at: Utc::now(),
        }
    }

    pub fn count_seconds_left(
        &self,
        (usual, before): (Option<i64>, i64),
        now: DateTime<Utc>,
    ) -> i64 {
        let usual = usual.unwrap_or(FIRST_GUESS_SECONDS);
        let spent = self
            .started_at
            .map_or(0, |start| (now - start).num_seconds());
        if self.state == FileState::Running && spent > usual * SLOW_TIMES {
            let next_try = Duration::minutes(LATE_MINUTES).num_seconds() - spent;
            return next_try.max(0) + usual;
        }
        (usual * (before + 1) - spent).max(SHORTEST_GUESS_SECONDS)
    }
}

impl SceneVideo {
    pub fn is_file_current(&self) -> bool {
        let file = self.file.as_ref();
        file.is_some_and(|file| {
            file.state == FileState::Ready && has_same_scenes(&file.scenes, &self.scenes)
        })
    }

    pub fn has_file(&self) -> bool {
        let file = self.file.as_ref();
        file.is_some_and(|file| file.key.is_some())
    }

    pub fn has_picture(&self) -> bool {
        self.scenes.iter().any(|scene| scene.image_key.is_some())
    }
}

#[cfg(test)]
#[path = "video_file_tests.rs"]
mod tests;
