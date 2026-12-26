use axum::extract::FromRequest;
use axum::extract::Request;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::Json;
use serde::de::DeserializeOwned;
use serde_json::Value;

use kilat_core::domain::error::DomainError;

use super::error::ApiError;

pub trait RequestSchema: DeserializeOwned {
    fn validate_body(body: &Value) -> Result<(), String>;
}

pub struct ValidJson<T>(pub T);

pub fn format_issues(issues: &str) -> String {
    let lines: Vec<&str> = issues
        .lines()
        .map(|line| line.trim().trim_start_matches("- ").trim())
        .filter(|line| !line.is_empty())
        .collect();
    format!(
        "The request body is not valid: {}. Correct it and send it again.",
        lines.join("; ")
    )
}

pub fn read_valid_body<T: RequestSchema>(body: Value) -> Result<T, DomainError> {
    T::validate_body(&body).map_err(DomainError::InvalidInput)?;
    serde_json::from_value(body).map_err(|err| {
        DomainError::InvalidInput(format!(
            "The request body does not fit: {err}. Correct it and send it again."
        ))
    })
}

impl<S, T> FromRequest<S> for ValidJson<T>
where
    S: Send + Sync,
    T: RequestSchema,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(body) = Json::<Value>::from_request(request, state)
            .await
            .map_err(IntoResponse::into_response)?;
        let value = read_valid_body(body).map_err(|err| ApiError(err).into_response())?;
        Ok(Self(value))
    }
}

#[macro_export]
macro_rules! add_request_schema {
    ($($name:ty),+ $(,)?) => {
        $(
            impl $crate::http::valid_json::RequestSchema for $name {
                fn validate_body(body: &serde_json::Value) -> Result<(), String> {
                    use zod_rs::Schema;
                    Self::schema()
                        .validate(body)
                        .map(|_| ())
                        .map_err(|issues| $crate::http::valid_json::format_issues(&issues.to_string()))
                }
            }
        )+
    };
}

#[cfg(test)]
#[path = "valid_json_tests.rs"]
mod tests;
