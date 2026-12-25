use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use futures_util::stream::{try_unfold, Stream};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::work_copy::{build_work_key, WorkCopy, WorkEntry, WorkSource};
use kilat_core::infrastructure::secret_token::build_token_hash;

use crate::http::error::ApiResult;
use crate::http::AppState;
use crate::work_zip::{count_zip_bytes, ZipWriter};

const FILE_LINE: &str = "attachment; filename=\"zonehook-work.zip\"";
const PRIVATE_CACHE: &str = "private, no-store";
const OLD_LINK: &str = "This link does not work now. Log in to kilat to see your work, or answer \
    the email that had the link.";

struct WorkReader {
    media: Arc<dyn MediaStore>,
    entries: std::vec::IntoIter<WorkEntry>,
    writer: Option<ZipWriter>,
}

async fn find_copy(state: &AppState, token: &str) -> Result<Option<WorkCopy>, DomainError> {
    let key = build_work_key(&build_token_hash(token));
    let found = state.marketing.media.find_object(&key).await?;
    let copy = found.and_then(|object| serde_json::from_slice::<WorkCopy>(&object.bytes).ok());
    Ok(copy.filter(|copy| copy.ends_at > Utc::now()))
}

impl WorkReader {
    async fn load_entry(&self, entry: &WorkEntry) -> anyhow::Result<Vec<u8>> {
        let (key, size) = match &entry.source {
            WorkSource::Text(text) => return Ok(text.clone().into_bytes()),
            WorkSource::Media { key, size } => (key, *size),
        };
        let object = self.media.find_object(key).await?;
        let bytes = object.map(|object| object.bytes);
        let bytes = bytes.filter(|bytes| bytes.len() as u64 == size);
        bytes.ok_or_else(|| anyhow::anyhow!("The file {key} is not in the media store."))
    }

    async fn read_part(mut self) -> anyhow::Result<Option<(Vec<u8>, Self)>> {
        let Some(mut writer) = self.writer.take() else {
            return Ok(None);
        };
        let Some(entry) = self.entries.next() else {
            return Ok(Some((writer.write_end(), self)));
        };
        let bytes = self.load_entry(&entry).await.inspect_err(|error| {
            tracing::error!(%error, "A download of moved work stopped.");
        })?;
        let part = writer.write_file(&entry.name, &bytes)?;
        self.writer = Some(writer);
        Ok(Some((part, self)))
    }

    fn stream_parts(self) -> impl Stream<Item = anyhow::Result<Vec<u8>>> {
        try_unfold(self, Self::read_part)
    }
}

#[utoipa::path(get, path = "/api/v1/move/work/{token}", tag = "Plans",
    params(("token" = String, Path, description = "The secret part of the link in the email")),
    responses((status = 200, description = "A zip file with the words, the photos and the clips"),
              (status = 404, description = "The link is wrong or older than 90 days")))]
pub async fn download_work(
    State(state): State<Arc<AppState>>,
    Path(token): Path<String>,
) -> ApiResult<Response> {
    let Some(copy) = find_copy(&state, &token).await? else {
        return Ok((StatusCode::NOT_FOUND, OLD_LINK).into_response());
    };
    let sizes = copy.entries.iter();
    let sizes = sizes.map(|entry| (entry.name.as_str(), entry.get_size()));
    let length = count_zip_bytes(sizes).map_err(DomainError::Internal)?;
    let reader = WorkReader {
        media: state.marketing.media.clone(),
        entries: copy.entries.into_iter(),
        writer: Some(ZipWriter::default()),
    };
    let headers = [
        (CONTENT_TYPE, "application/zip".to_string()),
        (CONTENT_LENGTH, length.to_string()),
        (CONTENT_DISPOSITION, FILE_LINE.to_string()),
        (CACHE_CONTROL, PRIVATE_CACHE.to_string()),
    ];
    Ok((headers, Body::from_stream(reader.stream_parts())).into_response())
}
