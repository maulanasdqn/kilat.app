use std::sync::Arc;

use chrono::{Duration, Utc};
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::old_account::OldWorkspace;
use kilat_core::domain::old_work::SizedFiles;
use kilat_core::domain::work_copy::{build_work_key, WorkCopy, WORK_DAYS};
use kilat_core::infrastructure::secret_token::{build_secret_token, build_token_hash};

use crate::file_mover::FileMover;
use crate::work_zip::count_zip_bytes;

const COPY_TYPE: &str = "application/json";
pub const WORK_PATH: &str = "/api/v1/move/work/";

pub struct WorkMaker {
    pub files: FileMover,
    pub media: Arc<dyn MediaStore>,
    pub site_url: String,
}

impl WorkMaker {
    async fn move_files(&self, old: &OldWorkspace) -> anyhow::Result<SizedFiles> {
        let moved = self.files.move_files(&old.list_all_files()).await?;
        let mut sized = SizedFiles::new();
        for (key, file) in moved {
            let object = self.media.find_object(&file.key).await?;
            let size = object.map(|object| object.bytes.len() as u64);
            if let Some(size) = size {
                sized.insert(key, (file, size));
            }
        }
        Ok(sized)
    }

    pub async fn save_work(&self, old: &OldWorkspace) -> anyhow::Result<Option<String>> {
        if old.drafts.is_empty() && old.archive.is_empty() {
            return Ok(None);
        }
        let entries = old.list_work(&self.move_files(old).await?);
        let sizes = entries.iter();
        count_zip_bytes(
            sizes.map(|entry| (entry.name.as_str(), entry.get_size().unwrap_or_default())),
        )?;
        let copy = WorkCopy {
            ends_at: Utc::now() + Duration::days(WORK_DAYS),
            entries,
        };
        let token = build_secret_token();
        let object = MediaObject {
            bytes: serde_json::to_vec(&copy)?,
            content_type: COPY_TYPE.to_string(),
        };
        let key = build_work_key(&build_token_hash(&token));
        self.media.save_object(&key, &object).await?;
        let site = self.site_url.trim_end_matches('/');
        Ok(Some(format!("{site}{WORK_PATH}{token}")))
    }
}
