use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::{build_video_key, MediaObject};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::port::Result;
use kilat_core::domain::scene_port::{ScenePicture, SceneRendering, VideoFileRepository};
use kilat_core::domain::video_file::{VideoFile, MAX_FILE_TRIES};
use tokio::sync::watch;

const MAKE_TIMEOUT: Duration = Duration::from_secs(300);
const TOO_LONG: &str = "The video took more than 5 minutes.";
const VIDEO_TYPE: &str = "video/mp4";
const MAKE_FAILED: &str = "kilat could not make this video. Try again.";
pub const PICTURE_GONE: &str = "kilat could not find a photo. Use a different photo.";

pub struct MakerPorts {
    pub files: Arc<dyn VideoFileRepository>,
    pub media: Arc<dyn MediaStore>,
    pub renderer: Arc<dyn SceneRendering>,
}

pub struct SceneMaker {
    ports: MakerPorts,
    pause: Duration,
}

fn find_problem(error: &DomainError) -> String {
    match error {
        DomainError::InvalidInput(text) => text.clone(),
        _ => MAKE_FAILED.to_string(),
    }
}

impl SceneMaker {
    pub fn new(ports: MakerPorts, pause: Duration) -> Self {
        Self { ports, pause }
    }

    pub async fn run(&self, mut shutdown: watch::Receiver<bool>) {
        while !*shutdown.borrow() {
            match self.build_next().await {
                Ok(true) => continue,
                Ok(false) => {}
                Err(error) => tracing::error!(%error, "A video of a post did not start."),
            }
            tokio::select! {
                _ = shutdown.changed() => {}
                () = tokio::time::sleep(self.pause) => {}
            }
        }
    }

    pub async fn build_next(&self) -> Result<bool> {
        let Some(owned) = self.ports.files.claim_file(Utc::now()).await? else {
            return Ok(false);
        };
        let (id, file) = (owned.file.id, &owned.file);
        let made = if file.tries > MAX_FILE_TRIES {
            Err(MAKE_FAILED.to_string())
        } else {
            let made = tokio::time::timeout(MAKE_TIMEOUT, self.build_file(file)).await;
            made.unwrap_or_else(|_| Err(DomainError::Upstream(TOO_LONG.to_string())))
                .map_err(|error| {
                    tracing::warn!(%id, %error, "A video of a post failed.");
                    find_problem(&error)
                })
        };
        let end = file.build_end(made);
        self.ports.files.save_file_end(owned.post_id, &end).await?;
        Ok(true)
    }

    async fn load_pictures(&self, file: &VideoFile) -> Result<Vec<ScenePicture>> {
        let mut rows = Vec::new();
        for scene in &file.scenes {
            let picture = match &scene.image_key {
                Some(key) => {
                    let found = self.ports.media.find_object(key).await?;
                    let error = || DomainError::InvalidInput(PICTURE_GONE.to_string());
                    Some(found.ok_or_else(error)?.bytes)
                }
                None => None,
            };
            rows.push(ScenePicture {
                scene: scene.clone(),
                picture,
            });
        }
        Ok(rows)
    }

    async fn build_file(&self, file: &VideoFile) -> Result<String> {
        let rows = self.load_pictures(file).await?;
        let bytes = self
            .ports
            .renderer
            .render_scenes(&rows, file.brand.as_ref())
            .await?;
        let key = build_video_key(&format!("{}.mp4", file.id));
        let object = MediaObject {
            bytes,
            content_type: VIDEO_TYPE.to_string(),
        };
        self.ports.media.save_object(&key, &object).await?;
        Ok(key)
    }
}
