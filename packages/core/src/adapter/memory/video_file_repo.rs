use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemorySceneRepository};
use crate::domain::port::Result;
use crate::domain::scene::SceneVideo;
use crate::domain::scene_port::VideoFileRepository;
use crate::domain::video_file::{find_late_start, FileEnd, FileState, OwnedFile, VideoFile};

type Row<'a> = ((Uuid, Uuid), &'a mut VideoFile);

impl MemorySceneRepository {
    fn update_files(&self, mut change: impl FnMut(Row<'_>) -> bool) -> Vec<OwnedFile> {
        let mut rows = lock(&self.rows);
        let mut changed = Vec::new();
        for ((workspace_id, post_id), video) in rows.iter_mut() {
            let Some(file) = &mut video.file else {
                continue;
            };
            if change(((*workspace_id, *post_id), file)) {
                changed.push(OwnedFile {
                    workspace_id: *workspace_id,
                    post_id: *post_id,
                    file: file.clone(),
                });
            }
        }
        changed
    }
}

fn can_start(video: &SceneVideo) -> bool {
    !video.file.as_ref().is_some_and(VideoFile::is_open)
}

#[async_trait]
impl VideoFileRepository for MemorySceneRepository {
    async fn start_file(&self, target: (Uuid, Uuid), file: &VideoFile) -> Result<bool> {
        let mut rows = lock(&self.rows);
        let found = rows.get_mut(&target).filter(|video| can_start(video));
        let is_found = found.is_some();
        if let Some(video) = found {
            video.file = Some(file.clone());
        }
        Ok(is_found)
    }

    async fn claim_file(&self, now: DateTime<Utc>) -> Result<Option<OwnedFile>> {
        let late = find_late_start(now);
        let mut is_taken = false;
        let claimed = self.update_files(|(_, file)| {
            let is_late = file.started_at.is_some_and(|start| start < late);
            let is_open =
                file.state == FileState::Waiting || (file.state == FileState::Running && is_late);
            if is_taken || !is_open {
                return false;
            }
            is_taken = true;
            file.state = FileState::Running;
            file.started_at = Some(now);
            file.tries += 1;
            true
        });
        Ok(claimed.into_iter().next())
    }

    async fn save_file_end(&self, post_id: Uuid, end: &FileEnd) -> Result<bool> {
        let changed = self.update_files(|((_, id), file)| {
            let is_same = id == post_id && file.id == end.id && file.state == FileState::Running;
            if is_same {
                file.state = end.state;
                file.key.clone_from(&end.key);
                file.problem.clone_from(&end.problem);
                file.ended_at = Some(end.ended_at);
            }
            is_same
        });
        Ok(!changed.is_empty())
    }

    async fn load_usual_seconds(&self) -> Result<Option<i64>> {
        Ok(None)
    }

    async fn count_before(&self, asked_at: DateTime<Utc>) -> Result<i64> {
        let before = self.update_files(|(_, file)| file.is_open() && file.asked_at < asked_at);
        Ok(i64::try_from(before.len()).unwrap_or(0))
    }

    async fn list_news(&self, workspace_id: Uuid) -> Result<Vec<OwnedFile>> {
        Ok(self.update_files(|((owner, _), file)| owner == workspace_id && !file.is_seen))
    }

    async fn save_seen(&self, workspace_id: Uuid, post_id: Uuid) -> Result<()> {
        self.update_files(|(target, file)| {
            if target == (workspace_id, post_id) && !file.is_open() {
                file.is_seen = true;
            }
            false
        });
        Ok(())
    }

    async fn take_untold(&self, before: DateTime<Utc>) -> Result<Vec<OwnedFile>> {
        let mut told = lock(&self.told);
        Ok(self.update_files(|(_, file)| {
            let is_old = file.ended_at.is_some_and(|end| end < before);
            !file.is_open() && is_old && told.insert(file.id)
        }))
    }
}
