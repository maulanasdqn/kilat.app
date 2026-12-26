use async_trait::async_trait;
use uuid::Uuid;

use super::media::{ImageTarget, MediaObject};
use super::port::Result;

#[async_trait]
pub trait MediaStore: Send + Sync {
    async fn save_object(&self, key: &str, object: &MediaObject) -> Result<()>;
    async fn find_object(&self, key: &str) -> Result<Option<MediaObject>>;
    async fn delete_object(&self, key: &str) -> Result<()>;
    async fn find_size(&self, key: &str) -> Result<Option<u64>> {
        let object = self.find_object(key).await?;
        Ok(object.map(|object| object.bytes.len() as u64))
    }
}

#[async_trait]
pub trait PictureSource: Send + Sync {
    fn can_read(&self, url: &str) -> bool;
    async fn fetch_picture(&self, url: &str) -> Result<MediaObject>;
}

#[async_trait]
pub trait ImageIndex: Send + Sync {
    async fn list_unsaved_images(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<ImageTarget>>;
    async fn save_image_key(&self, target: &ImageTarget, key: &str) -> Result<()>;
}
