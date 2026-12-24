use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use uuid::Uuid;

use crate::domain::error::DomainError;
use crate::domain::media::{build_image_key, ImageTarget, MediaObject, FAILED_IMAGE_KEY};
use crate::domain::media_port::{ImageIndex, MediaStore};
use crate::domain::port::Result;

const IMAGE_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
const IMAGE_TYPE_PREFIX: &str = "image/";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct MirrorReport {
    pub saved: usize,
    pub failed: usize,
}

pub struct ImageMirror {
    http: reqwest::Client,
    media: Arc<dyn MediaStore>,
    index: Arc<dyn ImageIndex>,
}

impl ImageMirror {
    pub fn new(media: Arc<dyn MediaStore>, index: Arc<dyn ImageIndex>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(IMAGE_TIMEOUT)
            .build()
            .unwrap_or_default();
        Self { http, media, index }
    }

    pub async fn save_images(&self, tenant_id: Uuid, limit: i64) -> Result<MirrorReport> {
        let targets = self.index.list_unsaved_images(tenant_id, limit).await?;
        let mut report = MirrorReport::default();
        for target in &targets {
            let key = match self.save_image(target).await {
                Ok(key) => {
                    report.saved += 1;
                    key
                }
                Err(err) => {
                    tracing::warn!(url = %target.image_url, error = %err, "Skipped an image that did not download.");
                    report.failed += 1;
                    FAILED_IMAGE_KEY.to_string()
                }
            };
            self.index.save_image_key(target, &key).await?;
        }
        Ok(report)
    }

    pub async fn save_one(&self, target: &ImageTarget) -> Result<String> {
        let key = self.save_image(target).await?;
        self.index.save_image_key(target, &key).await?;
        Ok(key)
    }

    async fn save_image(&self, target: &ImageTarget) -> Result<String> {
        let key = build_image_key(&target.image_url);
        if self.media.find_object(&key).await?.is_some() {
            return Ok(key);
        }
        let object = self.fetch_image(&target.image_url).await?;
        self.media.save_object(&key, &object).await?;
        Ok(key)
    }

    async fn fetch_image(&self, url: &str) -> Result<MediaObject> {
        let map_error = |err: reqwest::Error| {
            DomainError::Upstream(format!("The image {url} did not download: {err}."))
        };
        let response = self.http.get(url).send().await.map_err(map_error)?;
        let response = response.error_for_status().map_err(map_error)?;
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_string();
        if !content_type.starts_with(IMAGE_TYPE_PREFIX) {
            return Err(DomainError::Upstream(format!(
                "The link {url} gave \"{content_type}\", not an image."
            )));
        }
        let bytes = response.bytes().await.map_err(map_error)?;
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(DomainError::Upstream(format!(
                "The image {url} has {} bytes. The limit is {MAX_IMAGE_BYTES}.",
                bytes.len()
            )));
        }
        Ok(MediaObject {
            bytes: bytes.to_vec(),
            content_type,
        })
    }
}
