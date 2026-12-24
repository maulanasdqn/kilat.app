use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use crate::domain::marketing::{Product, Technique};
use crate::domain::marketing_port::VideoRepository;
use crate::domain::port::Result;
use crate::domain::video::{Video, VideoScript, VideoStatus, VideoTicket};

#[derive(Default)]
pub struct MemoryVideoRepository {
    videos: Mutex<Vec<Video>>,
}

impl MemoryVideoRepository {
    fn update(&self, id: Uuid, change: impl FnOnce(&mut Video)) {
        if let Some(video) = lock(&self.videos).iter_mut().find(|row| row.id == id) {
            change(video);
        }
    }
}

#[async_trait]
impl VideoRepository for MemoryVideoRepository {
    async fn create(&self, product: &Product, technique: &Technique) -> Result<Video> {
        let video = Video {
            id: Uuid::new_v4(),
            tenant_id: product.tenant_id,
            product_id: product.id,
            technique_id: technique.id,
            status: VideoStatus::Pending,
            scene: None,
            narration: None,
            caption: None,
            render_task_id: None,
            file_name: None,
            error: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        lock(&self.videos).push(video.clone());
        Ok(video)
    }

    async fn find(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Video>> {
        let rows = lock(&self.videos);
        let video = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(video.cloned())
    }

    async fn list(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Video>> {
        let rows = lock(&self.videos);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(owned
            .take(usize::try_from(limit).unwrap_or(0))
            .cloned()
            .collect())
    }

    async fn count_last_day(&self, tenant_id: Uuid) -> Result<i64> {
        let rows = lock(&self.videos);
        let count = rows.iter().filter(|row| row.tenant_id == tenant_id).count();
        Ok(i64::try_from(count).unwrap_or(i64::MAX))
    }

    async fn claim(&self, ticket: &VideoTicket) -> Result<Option<Video>> {
        let mut rows = lock(&self.videos);
        let found = rows.iter_mut().find(|row| row.id == ticket.video_id);
        Ok(found
            .filter(|video| {
                video.status == VideoStatus::Pending
                    || (video.status == VideoStatus::Running && ticket.is_redelivered)
            })
            .map(|video| {
                video.status = VideoStatus::Running;
                video.clone()
            }))
    }

    async fn load_pending_ids(&self) -> Result<Vec<Uuid>> {
        let rows = lock(&self.videos);
        Ok(rows
            .iter()
            .filter(|row| row.status == VideoStatus::Pending)
            .map(|row| row.id)
            .collect())
    }

    async fn save_script(&self, id: Uuid, script: &VideoScript) -> Result<()> {
        self.update(id, |video| {
            video.scene = Some(script.scene.clone());
            video.narration = Some(script.narration.clone());
            video.caption = Some(script.caption.clone());
        });
        Ok(())
    }

    async fn save_render_task(&self, id: Uuid, task_id: &str) -> Result<()> {
        self.update(id, |video| video.render_task_id = Some(task_id.to_string()));
        Ok(())
    }

    async fn set_completed(&self, id: Uuid, file_name: &str) -> Result<()> {
        self.update(id, |video| {
            video.status = VideoStatus::Completed;
            video.file_name = Some(file_name.to_string());
        });
        Ok(())
    }

    async fn set_failed(&self, id: Uuid, error: &str) -> Result<()> {
        self.update(id, |video| {
            video.status = VideoStatus::Failed;
            video.error = Some(error.to_string());
        });
        Ok(())
    }
}
