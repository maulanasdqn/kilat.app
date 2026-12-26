use std::path::PathBuf;

use async_trait::async_trait;

use crate::domain::error::DomainError;
use crate::domain::media::MediaObject;
use crate::domain::media_port::MediaStore;
use crate::domain::port::Result;

const TYPE_SUFFIX: &str = ".type";

pub struct DiskMediaStore {
    root: PathBuf,
}

impl DiskMediaStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn build_path(&self, key: &str, suffix: &str) -> Result<PathBuf> {
        if key.split('/').any(|part| part.is_empty() || part == "..") {
            return Err(DomainError::InvalidInput(format!(
                "The media key \"{key}\" is not valid. Use parts with no \"..\"."
            )));
        }
        Ok(self.root.join(format!("{key}{suffix}")))
    }
}

#[expect(clippy::needless_pass_by_value)]
fn map_io_error(err: std::io::Error) -> DomainError {
    DomainError::Internal(anyhow::anyhow!(
        "The media file did not save or load: {err}."
    ))
}

#[async_trait]
impl MediaStore for DiskMediaStore {
    async fn save_object(&self, key: &str, object: &MediaObject) -> Result<()> {
        let path = self.build_path(key, "")?;
        if let Some(folder) = path.parent() {
            tokio::fs::create_dir_all(folder)
                .await
                .map_err(map_io_error)?;
        }
        tokio::fs::write(&path, &object.bytes)
            .await
            .map_err(map_io_error)?;
        let type_path = self.build_path(key, TYPE_SUFFIX)?;
        tokio::fs::write(type_path, &object.content_type)
            .await
            .map_err(map_io_error)
    }

    async fn find_object(&self, key: &str) -> Result<Option<MediaObject>> {
        let path = self.build_path(key, "")?;
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(map_io_error(err)),
        };
        let type_path = self.build_path(key, TYPE_SUFFIX)?;
        let content_type = tokio::fs::read_to_string(type_path)
            .await
            .unwrap_or_default();
        Ok(Some(MediaObject {
            bytes,
            content_type,
        }))
    }

    async fn delete_object(&self, key: &str) -> Result<()> {
        for suffix in ["", TYPE_SUFFIX] {
            match tokio::fs::remove_file(self.build_path(key, suffix)?).await {
                Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
                    return Err(map_io_error(err));
                }
                _ => {}
            }
        }
        Ok(())
    }

    async fn find_size(&self, key: &str) -> Result<Option<u64>> {
        let path = self.build_path(key, "")?;
        match tokio::fs::metadata(&path).await {
            Ok(facts) => Ok(Some(facts.len())),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(map_io_error(err)),
        }
    }
}

#[cfg(test)]
#[path = "disk_media_tests.rs"]
mod tests;
