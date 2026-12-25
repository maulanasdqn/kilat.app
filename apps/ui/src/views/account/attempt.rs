use std::future::Future;

use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::connection::read_loss;

const MIN_PASSWORD_LENGTH: usize = 10;
const CONFLICT: u16 = 409;

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub title: String,
    pub detail: String,
    pub is_connection_lost: bool,
    pub is_conflict: bool,
}

impl Problem {
    pub fn build(title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: detail.into(),
            is_connection_lost: false,
            is_conflict: false,
        }
    }
}

impl From<ApiError> for Problem {
    fn from(error: ApiError) -> Self {
        match error {
            ApiError::Status(CONFLICT, text) => {
                let (title, detail) = text.split_once(". ").unwrap_or((&text, ""));
                Self {
                    is_conflict: true,
                    ..Self::build(title, detail)
                }
            }
            error if error.is_signed_out() => {
                Self::build(error.to_string(), "Check both, or set a new password.")
            }
            error => Self {
                is_connection_lost: error.find_loss().is_some(),
                ..Self::build(error.to_string(), "")
            },
        }
    }
}

pub fn validate_password(password: &str) -> Result<(), Problem> {
    let length = password.chars().count();
    if length < MIN_PASSWORD_LENGTH {
        return Err(Problem::build(
            "This password is too short",
            format!("Use at least {MIN_PASSWORD_LENGTH} characters. It has {length}."),
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
pub struct Attempt {
    problem: Signal<Option<Problem>>,
    is_running: Signal<bool>,
}

impl Attempt {
    pub fn is_running(&self) -> bool {
        (self.is_running)()
    }

    pub fn find_problem(&self) -> Option<Problem> {
        (self.problem)()
    }

    pub fn has_problem(&self) -> bool {
        self.problem.read().is_some()
    }

    pub fn close_problem(mut self) {
        if self.problem.peek().is_some() {
            self.problem.set(None);
        }
    }

    pub fn start(mut self, work: impl Future<Output = Result<(), Problem>> + 'static) {
        if *self.is_running.peek() {
            return;
        }
        self.is_running.set(true);
        self.problem.set(None);
        spawn(async move {
            self.problem.set(work.await.err());
            self.is_running.set(false);
        });
    }
}

pub fn use_attempt() -> Attempt {
    let mut attempt = use_steady_attempt();
    use_effect(move || {
        let is_back = read_loss().is_none();
        let problem = attempt.problem.peek().clone();
        if is_back && problem.is_some_and(|problem| problem.is_connection_lost) {
            attempt.problem.set(None);
        }
    });
    attempt
}

pub fn use_steady_attempt() -> Attempt {
    Attempt {
        problem: use_signal(|| None),
        is_running: use_signal(|| false),
    }
}

#[component]
pub fn ShowProblemBox(attempt: Attempt, #[props(default)] action: Option<Element>) -> Element {
    let Some(problem) = (attempt.problem)() else {
        return rsx! {};
    };
    rsx! {
        div { role: "alert", class: "rounded-lg bg-destructive/20 p-4 text-foreground",
            p { class: "font-semibold", "{problem.title}" }
            if !problem.detail.is_empty() {
                p { class: "mt-1 text-sm", "{problem.detail}" }
            }
            {action}
        }
    }
}

#[cfg(test)]
#[path = "attempt_tests.rs"]
mod tests;
