use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;

use super::lock;
use crate::domain::media::MediaObject;
use crate::domain::media_port::MediaStore;
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryMediaStore {
    objects: Mutex<HashMap<String, MediaObject>>,
}

#[async_trait]
impl MediaStore for MemoryMediaStore {
    async fn save_object(&self, key: &str, object: &MediaObject) -> Result<()> {
        lock(&self.objects).insert(key.to_string(), object.clone());
        Ok(())
    }

    async fn find_object(&self, key: &str) -> Result<Option<MediaObject>> {
        Ok(lock(&self.objects).get(key).cloned())
    }

    async fn delete_object(&self, key: &str) -> Result<()> {
        lock(&self.objects).remove(key);
        Ok(())
    }
}
