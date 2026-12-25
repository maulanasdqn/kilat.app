use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::own_brand_calls::load_post_part;
use crate::api::post_list_types::PostList;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::browser::wait_for_millis;
use crate::browser::wait_for_tab;

const POLL_MILLIS: u32 = 1_500;
const LIST_POLL_MILLIS: u32 = 3_000;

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

pub type LoadedList = Resource<Result<PostList, ApiError>>;

async fn update_list(mut found: LoadedList, path: String) -> bool {
    let list = fetch_json::<PostList>(&path).await;
    let is_loaded = list.is_ok();
    if is_loaded {
        found.set(Some(list));
    }
    is_loaded
}

pub fn use_list_poll(found: LoadedList, path: Callback<(), String>) {
    use_resource(move || {
        let is_writing = matches!(&*found.read(), Some(Ok(list)) if list.is_writing());
        let path = path.call(());
        async move {
            if !is_writing {
                return;
            }
            loop {
                wait_for_millis(LIST_POLL_MILLIS).await;
                if update_list(found, path.clone()).await {
                    return;
                }
            }
        }
    });
    use_future(move || async move {
        loop {
            wait_for_tab().await;
            update_list(found, path.call(())).await;
        }
    });
}
