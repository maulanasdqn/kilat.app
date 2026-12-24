use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;

use dioxus::prelude::*;

use crate::browser::wait_for_millis;

const LOOK_MILLIS: u32 = 300;
const MAX_ANSWERS: usize = 60;
const WAITS: [u32; 4] = [2_000, 5_000, 10_000, 30_000];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loss {
    Connection,
    Server,
}

static LOSS: GlobalSignal<Option<Loss>> = Signal::global(|| None);
static HAS_LOGIN_ENDED: GlobalSignal<bool> = Signal::global(|| false);

thread_local! {
    static ANSWERS: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static ANSWERED_AT: Cell<f64> = const { Cell::new(0.0) };
    static OLD_COUNT: Cell<u32> = const { Cell::new(0) };
    static IS_SIGNED_IN: Cell<bool> = const { Cell::new(false) };
}

#[cfg(target_arch = "wasm32")]
pub fn get_now() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn get_now() -> f64 {
    0.0
}

pub fn get_wait_millis(tries: usize) -> u32 {
    WAITS[tries.min(WAITS.len() - 1)]
}

pub fn read_loss() -> Option<Loss> {
    LOSS()
}

pub fn has_login_ended() -> bool {
    HAS_LOGIN_ENDED()
}

pub fn get_answer_time() -> f64 {
    ANSWERED_AT.get()
}

pub fn get_old_count() -> u32 {
    OLD_COUNT.get()
}

pub fn is_signed_in() -> bool {
    IS_SIGNED_IN.get()
}

pub fn save_signed_in(is_signed_in: bool) {
    IS_SIGNED_IN.set(is_signed_in);
    if !is_signed_in {
        ANSWERS.with_borrow_mut(HashMap::clear);
    }
}

pub fn save_loss(loss: Loss) {
    if *LOSS.peek() != Some(loss) {
        *LOSS.write() = Some(loss);
    }
}

pub fn delete_loss() {
    ANSWERED_AT.set(get_now());
    if LOSS.peek().is_some() {
        *LOSS.write() = None;
    }
}

pub fn save_answer(address: &str, body: &str) {
    if !is_signed_in() {
        return;
    }
    ANSWERS.with_borrow_mut(|answers| {
        if answers.len() >= MAX_ANSWERS && !answers.contains_key(address) {
            answers.clear();
        }
        answers.insert(address.to_string(), body.to_string());
    });
}

pub fn find_old_answer(address: &str) -> Option<String> {
    let found = ANSWERS.with_borrow(|answers| answers.get(address).cloned());
    if found.is_some() {
        OLD_COUNT.set(OLD_COUNT.get() + 1);
    }
    found
}

pub async fn wait_for_connection() {
    while LOSS.peek().is_some() {
        wait_for_millis(LOOK_MILLIS).await;
    }
}

pub async fn wait_for_login() {
    *HAS_LOGIN_ENDED.write() = true;
    while *HAS_LOGIN_ENDED.peek() {
        wait_for_millis(LOOK_MILLIS).await;
    }
}

pub fn restore_login() {
    *HAS_LOGIN_ENDED.write() = false;
}

#[cfg(test)]
#[path = "connection_tests.rs"]
mod tests;
