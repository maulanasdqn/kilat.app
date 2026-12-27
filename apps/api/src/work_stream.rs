use std::sync::Arc;

use chrono::{NaiveDate, Utc};
use futures_util::stream::{try_unfold, Stream};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::work_copy::{WorkEntry, WorkSource};

use crate::file_mover::find_picture_end;
use crate::work_zip::ZipWriter;

const LOST_NAME: &str = "missing files.txt";
const LOST_LINE: &str = "kilat did not find these files:";
const CLIP_END: &str = "mp4";

pub struct WorkReader {
    media: Arc<dyn MediaStore>,
    entries: std::vec::IntoIter<WorkEntry>,
    writer: Option<ZipWriter>,
    lost: Vec<String>,
    today: NaiveDate,
}

fn build_full_name(name: &str, content_type: &str) -> String {
    let end = find_picture_end(content_type).unwrap_or(CLIP_END);
    format!("{name}.{end}")
}

impl WorkReader {
    pub fn new(media: Arc<dyn MediaStore>, entries: Vec<WorkEntry>) -> Self {
        Self {
            media,
            entries: entries.into_iter(),
            writer: Some(ZipWriter::default()),
            lost: Vec::new(),
            today: Utc::now().date_naive(),
        }
    }

    async fn load_entry(&self, entry: WorkEntry) -> anyhow::Result<(String, Option<Vec<u8>>)> {
        let (key, size) = match entry.source {
            WorkSource::Text(text) => return Ok((entry.name, Some(text.into_bytes()))),
            WorkSource::Media { key, size } => (key, size),
        };
        let object = self.media.find_object(&key).await?;
        let Some(size) = size else {
            return Ok(match object {
                Some(object) => {
                    let name = build_full_name(&entry.name, &object.content_type);
                    (name, Some(object.bytes))
                }
                None => (entry.name, None),
            });
        };
        let bytes = object.map(|object| object.bytes);
        let bytes = bytes.filter(|bytes| bytes.len() as u64 == size);
        let bytes =
            bytes.ok_or_else(|| anyhow::anyhow!("The file {key} is not in the media store."))?;
        Ok((entry.name, Some(bytes)))
    }

    fn write_last_part(&self, mut writer: ZipWriter) -> anyhow::Result<Vec<u8>> {
        let mut part = Vec::new();
        if !self.lost.is_empty() {
            let text = format!("{LOST_LINE}\n{}\n", self.lost.join("\n"));
            part = writer.write_file((LOST_NAME, self.today), text.as_bytes())?;
        }
        part.extend(writer.write_end());
        Ok(part)
    }

    async fn read_part(mut self) -> anyhow::Result<Option<(Vec<u8>, Self)>> {
        let Some(mut writer) = self.writer.take() else {
            return Ok(None);
        };
        let Some(entry) = self.entries.next() else {
            return Ok(Some((self.write_last_part(writer)?, self)));
        };
        let day = entry.find_day().unwrap_or(self.today);
        let (name, bytes) = self.load_entry(entry).await.inspect_err(|error| {
            tracing::error!(%error, "A download of work stopped.");
        })?;
        let part = if let Some(bytes) = bytes {
            writer.write_file((&name, day), &bytes)?
        } else {
            self.lost.push(name);
            Vec::new()
        };
        self.writer = Some(writer);
        Ok(Some((part, self)))
    }

    pub fn stream_parts(self) -> impl Stream<Item = anyhow::Result<Vec<u8>>> {
        try_unfold(self, Self::read_part)
    }
}
