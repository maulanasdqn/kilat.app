use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::post_types::Post;
use crate::api::post_types::PostRequest;
use crate::api::post_types::PostState;
use crate::api::word_store::build_draft_key;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::api::word_store::StoredDraft;

#[derive(Clone, Copy)]
pub struct DraftStore(Signal<String>);

impl DraftStore {
    pub fn save_post_id(&self, request: &PostRequest, post_id: &str) {
        let stored = StoredDraft {
            request: request.clone(),
            post_id: Some(post_id.to_string()),
        };
        save_words(&self.0.peek(), &stored);
    }
}

async fn is_post_done(id: &str) -> bool {
    match fetch_json::<Post>(&format!("/posts/{id}")).await {
        Ok(post) => post.state == PostState::Ready,
        Err(error) => error.is_missing(),
    }
}

async fn load_open_draft(key: &str) -> Option<StoredDraft> {
    let stored = load_words::<StoredDraft>(key).await?;
    if let Some(id) = &stored.post_id {
        if is_post_done(id).await {
            delete_words(key);
            return None;
        }
    }
    Some(stored)
}

pub fn has_words(request: &PostRequest) -> bool {
    let texts = [&request.idea, &request.product_text];
    let has_text = texts.into_iter().flatten().any(|text| !text.is_empty());
    has_text || request.image_key.is_some() || request.product_id.is_some()
}

pub fn use_draft_store(mut draft: Signal<PostRequest>) -> DraftStore {
    let key = use_signal(|| build_draft_key(draft.peek().ad_id.as_deref()));
    let mut known = use_signal(|| None);
    use_future(move || async move {
        let stored = load_open_draft(&key.peek().clone()).await;
        let stored = stored.unwrap_or_default();
        if has_words(&stored.request) && !has_words(&draft.peek()) {
            draft.set(stored.request.clone());
        }
        known.set(Some(stored));
    });
    use_effect(move || {
        let request = draft();
        let Some(stored) = known() else {
            return;
        };
        if stored.request == request {
            return;
        }
        let has_draft = has_words(&request);
        let post_id = None;
        let changed = StoredDraft { request, post_id };
        if has_draft {
            save_words(&key.peek(), &changed);
        } else {
            delete_words(&key.peek());
        }
        known.set(Some(changed));
    });
    DraftStore(key)
}

#[cfg(test)]
#[path = "stored_draft_tests.rs"]
mod tests;
