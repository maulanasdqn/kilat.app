use axum::http::header::{HeaderValue, ACCEPT_RANGES, CACHE_CONTROL, CONTENT_RANGE, CONTENT_TYPE};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::MediaObject;

use super::byte_range::ByteRange;

const PRIVATE_CACHE: &str = "private, no-cache";

fn build_part_answer(bytes: &[u8], range: ByteRange) -> Response {
    let length = bytes.len();
    match range {
        ByteRange::Full => bytes.to_vec().into_response(),
        ByteRange::Part(start, end) => {
            let line = format!("bytes {start}-{end}/{length}");
            let part = bytes.get(start..=end).unwrap_or_default().to_vec();
            (StatusCode::PARTIAL_CONTENT, [(CONTENT_RANGE, line)], part).into_response()
        }
        ByteRange::Wrong => {
            let line = format!("bytes */{length}");
            (StatusCode::RANGE_NOT_SATISFIABLE, [(CONTENT_RANGE, line)]).into_response()
        }
    }
}

pub fn build_object_answer(
    object: &MediaObject,
    range: Option<&str>,
) -> Result<Response, DomainError> {
    let bytes = &object.bytes;
    let mut answer = build_part_answer(bytes, ByteRange::parse(range, bytes.len()));
    let content_type = HeaderValue::from_str(&object.content_type);
    let content_type = content_type.map_err(|err| DomainError::Internal(err.into()))?;
    let fields = answer.headers_mut();
    fields.insert(CONTENT_TYPE, content_type);
    fields.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    fields.insert(CACHE_CONTROL, HeaderValue::from_static(PRIVATE_CACHE));
    Ok(answer)
}
