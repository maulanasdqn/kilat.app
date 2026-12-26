use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::domain::error::DomainError;
use crate::domain::port::Result;

#[expect(clippy::needless_pass_by_value)]
pub(crate) fn map_surreal_error(err: surrealdb::Error) -> DomainError {
    if err.is_already_exists() {
        tracing::warn!(error = %err.message(), "SurrealDB refused a second row.");
        return DomainError::AlreadyExists("This already exists.".to_string());
    }
    DomainError::Internal(anyhow::anyhow!(
        "The SurrealDB query failed: {}. Read the SurrealDB log and correct the query or the data.",
        err.message()
    ))
}

pub(crate) fn validate_found(count: usize, entity: &str, id: uuid::Uuid) -> Result<()> {
    if count == 0 {
        return Err(DomainError::NotFound(format!("{entity} {id}")));
    }
    Ok(())
}

pub(crate) fn validate_name(name: &str) -> Result<()> {
    let is_valid = !name.is_empty()
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
    if is_valid {
        return Ok(());
    }
    Err(DomainError::InvalidInput(format!(
        "The SurrealDB name \"{name}\" is not valid. Use letters, digits and underscores."
    )))
}

pub(super) fn read_row<T: DeserializeOwned>(row: Value) -> Result<T> {
    serde_json::from_value(row).map_err(|err| {
        DomainError::Internal(anyhow::anyhow!(
            "A SurrealDB row did not match the domain type: {err}. Check the stored fields."
        ))
    })
}
