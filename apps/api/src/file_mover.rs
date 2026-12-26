use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use kilat_core::application::draft_move::MovedFiles;
use kilat_core::domain::media::{build_picture_key, build_video_key, MediaObject, IMAGE_PREFIX};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::moved_work::{WorkFile, CLIP_NAME};

use crate::http::marketing::post_pictures::find_picture_type;

const CLIP_TYPE: &str = "video/mp4";
const CLIP_MARK: &[u8] = b"ftyp";
const PLAIN_COPY: &str = ".png";
const PICTURE_ENDS: [(&str, &str); 3] = [
    ("image/jpeg", "jpg"),
    ("image/png", "png"),
    ("image/webp", "webp"),
];

pub struct FileMover {
    folder: PathBuf,
    media: Arc<dyn MediaStore>,
}

fn build_path(folder: &Path, key: &str) -> Option<PathBuf> {
    let path = Path::new(key);
    let is_plain = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    is_plain.then(|| folder.join(path))
}

pub fn find_picture_end(content_type: &str) -> Option<&'static str> {
    let mut ends = PICTURE_ENDS.iter();
    let found = ends.find(|(name, _)| *name == content_type);
    found.map(|(_, end)| *end)
}

fn build_file(bytes: &[u8]) -> Option<(WorkFile, &'static str)> {
    let key = build_picture_key(bytes);
    if bytes.get(4..8) == Some(CLIP_MARK) {
        let hash = key.strip_prefix(IMAGE_PREFIX).unwrap_or(&key);
        let file = WorkFile {
            key: build_video_key(&format!("moved-{hash}.mp4")),
            name: CLIP_NAME.to_string(),
        };
        return Some((file, CLIP_TYPE));
    }
    let content_type = find_picture_type(bytes)?;
    let end = find_picture_end(content_type)?;
    let name = format!("picture.{end}");
    Some((WorkFile { key, name }, content_type))
}

impl FileMover {
    pub fn new(folder: PathBuf, media: Arc<dyn MediaStore>) -> Self {
        Self { folder, media }
    }

    async fn move_file(&self, key: &str) -> anyhow::Result<Option<WorkFile>> {
        for name in [key.to_string(), format!("{key}{PLAIN_COPY}")] {
            let Some(path) = build_path(&self.folder, &name) else {
                continue;
            };
            let Ok(bytes) = tokio::fs::read(&path).await else {
                continue;
            };
            let Some((file, content_type)) = build_file(&bytes) else {
                continue;
            };
            let object = MediaObject {
                bytes,
                content_type: content_type.to_string(),
            };
            self.media.save_object(&file.key, &object).await?;
            return Ok(Some(file));
        }
        Ok(None)
    }

    pub async fn move_files(&self, keys: &[&str]) -> anyhow::Result<MovedFiles> {
        let mut files = MovedFiles::new();
        for key in keys {
            if let Some(file) = self.move_file(key).await? {
                files.insert((*key).to_string(), file);
            }
        }
        Ok(files)
    }
}

#[cfg(test)]
#[path = "file_mover_tests.rs"]
mod tests;
