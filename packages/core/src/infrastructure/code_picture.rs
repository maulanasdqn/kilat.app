use std::fmt::Write;

use qrcode::{Color, EcLevel, QrCode};
use serde::Serialize;

use crate::domain::error::DomainError;

const EDGE: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct CodePicture {
    pub size: usize,
    pub path: String,
}

pub fn build_code_picture(text: &str) -> Result<CodePicture, DomainError> {
    let code = QrCode::with_error_correction_level(text, EcLevel::M)
        .map_err(|error| DomainError::Internal(anyhow::anyhow!("No QR code: {error}")))?;
    let width = code.width();
    let mut path = String::new();
    for (place, dot) in code.to_colors().iter().enumerate() {
        if *dot == Color::Dark {
            let (left, top) = (place % width + EDGE, place / width + EDGE);
            let _ = write!(path, "M{left} {top}h1v1h-1z");
        }
    }
    Ok(CodePicture {
        size: width + 2 * EDGE,
        path,
    })
}

#[cfg(test)]
#[path = "code_picture_tests.rs"]
mod tests;
