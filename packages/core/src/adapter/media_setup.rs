use std::path::PathBuf;
use std::sync::Arc;

use super::disk_media::DiskMediaStore;
use super::s3_media::{S3Config, S3MediaStore};
use crate::domain::media_port::MediaStore;
use crate::domain::port::Result;

const DEFAULT_MEDIA_DIR: &str = "./media";
const DEFAULT_REGION: &str = "us-east-1";
const DEFAULT_BUCKET: &str = "kilat-media";

fn read_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

pub fn build_disk_store(root: PathBuf) -> Arc<dyn MediaStore> {
    Arc::new(DiskMediaStore::new(root))
}

pub fn build_media_store() -> Result<Arc<dyn MediaStore>> {
    let Some(endpoint) = read_env("S3_ENDPOINT") else {
        let root = read_env("MEDIA_DIR").unwrap_or_else(|| DEFAULT_MEDIA_DIR.to_string());
        return Ok(build_disk_store(root.into()));
    };
    let config = S3Config {
        endpoint,
        bucket: read_env("S3_BUCKET").unwrap_or_else(|| DEFAULT_BUCKET.to_string()),
        region: read_env("S3_REGION").unwrap_or_else(|| DEFAULT_REGION.to_string()),
        access_key: read_env("S3_ACCESS_KEY").unwrap_or_default(),
        secret_key: read_env("S3_SECRET_KEY").unwrap_or_default(),
    };
    Ok(Arc::new(S3MediaStore::connect(&config)?))
}
