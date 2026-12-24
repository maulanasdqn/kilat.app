use std::time::Duration;

use reqwest::{Method, StatusCode};
use serde::de::DeserializeOwned;

use crate::domain::error::DomainError;
use crate::domain::port::Result;

pub const STRIPE_URL: &str = "https://api.stripe.com/v1";
const API_VERSION: &str = "2025-12-15.clover";
const TIMEOUT: Duration = Duration::from_secs(20);
const CARD_REFUSED: &str =
    "Your bank refused the card. You did not pay, and your plan is the same.";

pub type Form = Vec<(String, String)>;

pub struct Call<'a> {
    pub method: Method,
    pub path: String,
    pub form: Option<Form>,
    pub once: Option<&'a str>,
}

impl Call<'_> {
    pub fn build_new(path: &str, form: Form) -> Self {
        Self {
            method: Method::POST,
            path: path.to_string(),
            form: Some(form),
            once: None,
        }
    }

    pub fn build_read(path: String) -> Self {
        Self {
            method: Method::GET,
            path,
            form: None,
            once: None,
        }
    }

    pub fn build_stop(path: String) -> Self {
        Self {
            method: Method::DELETE,
            ..Self::build_read(path)
        }
    }
}

pub struct StripeClient {
    http: reqwest::Client,
    url: String,
    key: String,
}

fn build_failure(text: &str) -> DomainError {
    DomainError::Upstream(format!("payment: {text}"))
}

impl StripeClient {
    pub fn new(url: &str, key: &str) -> Result<Self> {
        let http = reqwest::Client::builder().timeout(TIMEOUT).build();
        Ok(Self {
            http: http.map_err(|error| DomainError::Internal(error.into()))?,
            url: url.trim_end_matches('/').to_string(),
            key: key.to_string(),
        })
    }

    pub async fn send<T: DeserializeOwned>(&self, call: Call<'_>) -> Result<T> {
        let request = self
            .http
            .request(call.method, format!("{}{}", self.url, call.path))
            .basic_auth(&self.key, Some(""))
            .header("Stripe-Version", API_VERSION);
        let request = match call.once {
            Some(once) => request.header("Idempotency-Key", once),
            None => request,
        };
        let request = match &call.form {
            Some(form) => request.form(form),
            None => request,
        };
        let answer = request.send().await;
        let answer = answer.map_err(|error| build_failure(&error.without_url().to_string()))?;
        match answer.status() {
            StatusCode::PAYMENT_REQUIRED => {
                Err(DomainError::QuotaExceeded(CARD_REFUSED.to_string()))
            }
            status if !status.is_success() => Err(build_failure(&format!("status {status}"))),
            _ => {
                let body = answer.json::<T>().await;
                body.map_err(|error| build_failure(&error.without_url().to_string()))
            }
        }
    }
}
