use std::cell::Cell;

use super::*;

fn build_error(text: &str) -> DomainError {
    DomainError::Internal(anyhow::anyhow!(
        "The test store failed with {text}. The retry must run the query again."
    ))
}

#[tokio::test]
async fn run_again_after_conflict() {
    let runs = Cell::new(0);
    let answer = run_with_retries(|| async {
        runs.set(runs.get() + 1);
        if runs.get() < 3 {
            return Err(build_error("Write conflict, retry the transaction."));
        }
        Ok(runs.get())
    });
    assert_eq!(answer.await.expect("The last run is good."), 3);
}

#[tokio::test]
async fn stop_after_other_error() {
    let runs = Cell::new(0);
    let answer: Result<()> = run_with_retries(|| async {
        runs.set(runs.get() + 1);
        Err(build_error("The table is not there."))
    })
    .await;
    assert!(answer.is_err());
    assert_eq!(runs.get(), 1);
}
