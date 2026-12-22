use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::port::Result;
use serde::de::DeserializeOwned;

use crate::draft_check::{validate_ads, validate_products};

pub fn parse_products(csv_text: &str) -> Result<Vec<ProductDraft>> {
    let drafts = parse_rows(csv_text)?;
    validate_products(&drafts)?;
    Ok(drafts)
}

pub fn parse_ads(csv_text: &str) -> Result<Vec<AdDraft>> {
    let drafts = parse_rows(csv_text)?;
    validate_ads(&drafts)?;
    Ok(drafts)
}

fn parse_rows<T: DeserializeOwned>(csv_text: &str) -> Result<Vec<T>> {
    let without_marker = csv_text.trim_start_matches('\u{feff}');
    csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(without_marker.as_bytes())
        .deserialize()
        .collect::<std::result::Result<Vec<T>, _>>()
        .map_err(|err| {
            DomainError::InvalidInput(format!("The CSV is not valid: {err}. Correct the row."))
        })
}
