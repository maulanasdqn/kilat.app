use std::sync::Arc;

use tokio::sync::Semaphore;

use crate::domain::error::DomainError;
use crate::domain::media::{MediaObject, PictureSize};
use crate::domain::media_port::MediaStore;
use crate::domain::port::Result;
use crate::infrastructure::picture_size::{
    build_small_picture, build_square_picture, build_wide_picture,
};

const MAX_BUILDS: usize = 2;
const SMALL_ENOUGH_BYTES: usize = 48 * 1024;

pub struct SmallPictures {
    media: Arc<dyn MediaStore>,
    builds: Semaphore,
}

impl SmallPictures {
    pub fn new(media: Arc<dyn MediaStore>) -> Self {
        Self {
            media,
            builds: Semaphore::new(MAX_BUILDS),
        }
    }

    pub async fn find_picture(&self, key: &str, size: PictureSize) -> Result<Option<MediaObject>> {
        let small_key = size.build_key(key);
        if let Some(object) = self.media.find_object(&small_key).await? {
            return Ok(Some(object));
        }
        let _build = self.builds.acquire().await.map_err(map_error)?;
        if let Some(object) = self.media.find_object(&small_key).await? {
            return Ok(Some(object));
        }
        let Some(object) = self.media.find_object(key).await? else {
            return Ok(None);
        };
        if size == PictureSize::Small && object.bytes.len() <= SMALL_ENOUGH_BYTES {
            return Ok(Some(object));
        }
        let small = build_or_copy(object, size).await?;
        if let Err(err) = self.media.save_object(&small_key, &small).await {
            tracing::warn!(key = %small_key, error = %err, "Did not save a small picture.");
        }
        Ok(Some(small))
    }
}

async fn build_or_copy(object: MediaObject, size: PictureSize) -> Result<MediaObject> {
    let build = move || match size {
        PictureSize::Square => build_square_picture(&object.bytes).unwrap_or(object),
        PictureSize::Wide => build_wide_picture(&object.bytes).unwrap_or(object),
        PictureSize::Small => match build_small_picture(&object.bytes) {
            Some(small) if small.bytes.len() < object.bytes.len() => small,
            _ => object,
        },
    };
    tokio::task::spawn_blocking(build).await.map_err(map_error)
}

fn map_error(err: impl std::fmt::Display) -> DomainError {
    DomainError::Internal(anyhow::anyhow!("The small picture failed: {err}."))
}

#[cfg(all(test, feature = "memory"))]
#[path = "small_pictures_tests.rs"]
mod tests;
