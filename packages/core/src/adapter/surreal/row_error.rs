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
