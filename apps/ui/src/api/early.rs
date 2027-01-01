use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde::Serialize;

use crate::api::answer::read_json;
use crate::api::answer::ApiError;
use crate::api::connection::get_now;
use crate::api::session::use_api;

const EARLY_MILLIS: f64 = 3_000.0;

thread_local! {
    static EARLY: RefCell<EarlyAnswers> = const { RefCell::new(EarlyAnswers { rows: Vec::new() }) };
    static STARTED_AT: Cell<f64> = const { Cell::new(0.0) };
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarlyAnswers {
    pub rows: Vec<(String, String)>,
}

impl EarlyAnswers {
    pub fn find_body(&self, path: &str) -> Option<&str> {
        let mut rows = self.rows.iter();
        let row = rows.find(|(address, _)| address == path)?;
        Some(&row.1)
    }

    pub fn find_start<T: DeserializeOwned>(&self, start: &str) -> Option<T> {
        let mut rows = self.rows.iter();
        let (_, body) = rows.find(|(address, _)| address.starts_with(start))?;
        read_json(body).ok()
    }

    pub fn find<T: DeserializeOwned>(&self, path: &str) -> Option<T> {
        read_json(self.find_body(path)?).ok()
    }
}

pub fn add_zone(path: &str, zone: &str) -> String {
    let join = if path.contains('?') { '&' } else { '?' };
    format!("{path}{join}time_zone={zone}")
}

pub fn install_early_answers() {
    let answers = use_server_cached(read_early_answers);
    use_hook(|| {
        if cfg!(target_arch = "wasm32") {
            EARLY.set(answers.clone());
            STARTED_AT.set(get_now());
        }
        provide_context(Rc::new(answers))
    });
}

pub fn use_early_answers() -> Rc<EarlyAnswers> {
    use_context::<Rc<EarlyAnswers>>()
}

pub fn find_early_answer(path: &str) -> Option<String> {
    if get_now() - STARTED_AT.get() > EARLY_MILLIS {
        delete_early_answers();
    }
    EARLY.with_borrow(|answers| answers.find_body(path).map(String::from))
}

pub fn delete_early_answers() {
    EARLY.take();
}

pub fn use_early_start<T: DeserializeOwned + 'static>(
    mut answer: Resource<Result<T, ApiError>>,
    build_path: impl FnOnce() -> Option<String>,
) {
    let early = use_early_answers();
    use_hook(|| {
        let found = build_path().and_then(|path| early.find::<T>(&path));
        if let Some(found) = found {
            answer.set(Some(Ok(found)));
        }
    });
}

pub fn use_zone_start<T: DeserializeOwned + 'static>(
    mut answer: Resource<Result<T, ApiError>>,
    build_path: impl FnOnce() -> String,
) {
    let early = use_early_answers();
    use_hook(|| {
        let start = add_zone(&build_path(), "");
        if let Some(found) = early.find_start::<T>(&start) {
            answer.set(Some(Ok(found)));
        }
    });
}

pub fn use_page_api<T: DeserializeOwned + 'static>(
    build_path: impl Fn() -> String + 'static,
) -> Resource<Result<T, ApiError>> {
    let build_path = Rc::new(build_path);
    let build = build_path.clone();
    let answer = use_api(move || {
        let path = build();
        async move { crate::api::client::fetch_json::<T>(&path).await }
    });
    use_early_start(answer, move || Some(build_path()));
    answer
}

pub fn use_is_loading<T: 'static>(answer: Resource<T>) -> bool {
    let mut has_loaded = use_signal(|| false);
    let is_waiting = matches!(answer.state()(), UseResourceState::Pending);
    use_effect(use_reactive!(|is_waiting| {
        if !is_waiting {
            has_loaded.set(true);
        }
    }));
    is_waiting && has_loaded()
}

#[cfg(feature = "server")]
fn read_early_answers() -> EarlyAnswers {
    let context = dioxus::fullstack::FullstackContext::current();
    let found = context.and_then(|context| context.extension::<EarlyAnswers>());
    found.unwrap_or_default()
}

#[cfg(not(feature = "server"))]
fn read_early_answers() -> EarlyAnswers {
    EarlyAnswers::default()
}

#[cfg(test)]
#[path = "early_tests.rs"]
mod tests;
