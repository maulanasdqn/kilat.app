use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::connection::wait_for_connection;
use crate::api::post_calls::save_post_words;
use crate::api::post_types::Post;
use crate::api::post_types::PostWords;
use crate::api::word_store::build_post_key;
use crate::api::word_store::delete_words;
use crate::api::word_store::save_words;
use crate::browser::wait_for_millis;
use crate::ui::late_state::save_state;

const PAUSE_MILLIS: u32 = 1_000;
const LOOK_MILLIS: u32 = 100;

#[derive(Default)]
struct Progress {
    version: Cell<u32>,
    saved: Cell<u32>,
    is_busy: Cell<bool>,
    has_change: Cell<bool>,
}

#[derive(Clone)]
pub struct WordSaver {
    id: String,
    is_moved: bool,
    progress: Rc<Progress>,
    is_late: Signal<bool>,
    changed: Signal<Option<Post>>,
}

pub fn can_save(words: &PostWords, is_moved: bool) -> bool {
    let has_line = !words.first_line.trim().is_empty();
    let has_text = !words.text.trim().is_empty();
    (has_line && has_text) || (is_moved && (has_line || has_text))
}

impl WordSaver {
    pub fn build(post: &Post, is_late: Signal<bool>, changed: Signal<Option<Post>>) -> Self {
        Self {
            id: post.id.clone(),
            is_moved: post.moved.is_some(),
            progress: Rc::default(),
            is_late,
            changed,
        }
    }

    pub fn has_change(&self) -> bool {
        self.progress.version.get() > 0
    }

    pub fn is_saved(&self) -> bool {
        self.progress.version.get() == self.progress.saved.get()
    }

    pub fn start(&self, words: PostWords) {
        let version = self.progress.version.get() + 1;
        self.progress.version.set(version);
        save_words(&build_post_key(&self.id), &words);
        save_state(self.is_late, true);
        if !can_save(&words, self.is_moved) {
            return;
        }
        let saver = self.clone();
        spawn_forever(async move {
            wait_for_millis(PAUSE_MILLIS).await;
            while let Err(error) = saver.save(&words, version).await {
                if error.find_loss().is_none() {
                    return;
                }
                wait_for_connection().await;
            }
        });
    }

    pub async fn save_now(&self, words: &PostWords) -> Result<(), ApiError> {
        let version = self.progress.version.get() + 1;
        self.progress.version.set(version);
        self.save(words, version).await
    }

    async fn save(&self, words: &PostWords, version: u32) -> Result<(), ApiError> {
        let progress = &self.progress;
        while progress.is_busy.get() {
            wait_for_millis(LOOK_MILLIS).await;
        }
        if progress.version.get() != version || progress.saved.get() == version {
            return Ok(());
        }
        progress.is_busy.set(true);
        let answer = save_post_words(&self.id, (words, progress.has_change.get())).await;
        progress.is_busy.set(false);
        let post = answer?;
        progress.has_change.set(true);
        progress.saved.set(version);
        if progress.version.get() == version {
            delete_words(&build_post_key(&self.id));
            save_state(self.is_late, false);
        }
        save_state(self.changed, Some(post));
        Ok(())
    }
}

#[cfg(test)]
#[path = "word_saver_tests.rs"]
mod tests;
