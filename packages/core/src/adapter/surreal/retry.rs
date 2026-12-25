use std::future::Future;
use std::time::Duration;

use crate::domain::error::DomainError;
use crate::domain::port::Result;

const MAX_TRIES: u32 = 8;
const PAUSE: Duration = Duration::from_millis(20);

fn is_conflict(error: &DomainError) -> bool {
    error.to_string().to_lowercase().contains("conflict")
}

pub async fn try_conflict_again<T, F>(run: impl Fn() -> F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    let mut tries = 1;
    loop {
        match run().await {
            Err(error) if is_conflict(&error) && tries < MAX_TRIES => {
                tokio::time::sleep(PAUSE * tries).await;
                tries += 1;
            }
            answer => return answer,
        }
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
