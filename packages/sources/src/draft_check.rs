use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::port::Result;
use reqwest::Url;

pub const MAX_IMPORT_ROWS: usize = 500;
const MAX_RATING: f64 = 5.0;
const MAX_CLICK_RATE_PERCENT: f64 = 100.0;

pub fn validate_products(drafts: &[ProductDraft]) -> Result<()> {
    validate_row_count(drafts.len())?;
    drafts.iter().enumerate().try_for_each(|(index, draft)| {
        let row = index + 1;
        validate_identity(row, &draft.source, &draft.source_url, &draft.title)?;
        validate_optional_url(row, "image_url", draft.image_url.as_deref())?;
        validate_count(row, "price", draft.price)?;
        validate_count(row, "sold_count", draft.sold_count)?;
        validate_range(row, "rating", draft.rating, MAX_RATING)
    })
}

pub fn validate_ads(drafts: &[AdDraft]) -> Result<()> {
    validate_row_count(drafts.len())?;
    drafts.iter().enumerate().try_for_each(|(index, draft)| {
        let row = index + 1;
        validate_identity(row, &draft.source, &draft.source_url, &draft.title)?;
        validate_optional_url(row, "landing_url", draft.landing_url.as_deref())?;
        validate_optional_url(row, "video_url", draft.video_url.as_deref())?;
        validate_count(row, "like_count", draft.like_count)?;
        validate_range(row, "click_rate", draft.click_rate, MAX_CLICK_RATE_PERCENT)
    })
}

fn validate_row_count(row_count: usize) -> Result<()> {
    if (1..=MAX_IMPORT_ROWS).contains(&row_count) {
        return Ok(());
    }
    Err(DomainError::InvalidInput(format!(
        "The import has {row_count} rows. Send 1 to {MAX_IMPORT_ROWS} rows."
    )))
}

fn validate_identity(row: usize, source: &str, source_url: &str, title: &str) -> Result<()> {
    if source.trim().is_empty() || title.trim().is_empty() {
        return Err(build_row_error(
            row,
            "source and title",
            "must not be empty",
        ));
    }
    validate_optional_url(row, "source_url", Some(source_url))
}

fn validate_optional_url(row: usize, field: &str, url: Option<&str>) -> Result<()> {
    let is_valid = url.is_none_or(|text| {
        Url::parse(text).is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https"))
    });
    if is_valid {
        return Ok(());
    }
    Err(build_row_error(row, field, "must be an http or https URL"))
}

fn validate_count(row: usize, field: &str, count: Option<i64>) -> Result<()> {
    if count.is_none_or(|number| number >= 0) {
        return Ok(());
    }
    Err(build_row_error(row, field, "must be 0 or more"))
}

fn validate_range(row: usize, field: &str, number: Option<f64>, maximum: f64) -> Result<()> {
    if number.is_none_or(|amount| (0.0..=maximum).contains(&amount)) {
        return Ok(());
    }
    Err(build_row_error(
        row,
        field,
        &format!("must be 0 to {maximum}"),
    ))
}

fn build_row_error(row: usize, field: &str, rule: &str) -> DomainError {
    DomainError::InvalidInput(format!("Row {row}: {field} {rule}. Correct the row."))
}
