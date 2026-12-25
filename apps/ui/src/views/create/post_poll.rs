use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::own_brand_calls::load_post_part;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::browser::wait_for_millis;

const POLL_MILLIS: u32 = 1_500;

pub type LoadedPost = Signal<Option<Result<Post, ApiError>>>;

pub fn use_post(id: ReadSignal<String>, version: Signal<i32>) -> LoadedPost {
    let mut post = use_signal(|| None);
    use_resource(move || {
        version();
        let path = format!("/posts/{id}");
        async move {
            loop {
                let found = load_post_part::<Post>((&id(), &path)).await;
                let is_writing = matches!(&found, Ok(post) if post.state == PostState::Writing);
                post.set(Some(found));
                if !is_writing {
                    return;
                }
                wait_for_millis(POLL_MILLIS).await;
            }
        }
    });
    post
}
