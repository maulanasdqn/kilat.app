use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::video_calls::build_file_path;
use crate::browser::copy_to_clipboard;
use crate::browser_media::save_image_file;
use crate::browser_media::save_media_file;
use crate::browser_media::send_shared_file;
use crate::browser_media::send_shared_post;
use crate::ui::icon::IconName;
use crate::ui::toast::Toasts;

const COPIED: &str = "The words are copied";
const COPIED_WITH_VIDEO: &str = "The words are copied. The video is in your downloads";
const COPIED_WITH_FILE: &str = "The words are copied. The picture is in your downloads";

async fn send_to_place(post: &Post, has_video: bool) -> &'static str {
    if has_video {
        let path = build_file_path(&post.id);
        if send_shared_file(&post.words.build_text(), &path)
            .await
            .is_empty()
        {
            save_media_file(&path);
            return COPIED_WITH_VIDEO;
        }
        return COPIED;
    }
    let key = post.product.image_key.as_deref();
    let answer = send_shared_post(&post.words.build_text(), key).await;
    match (answer.as_str(), key) {
        ("", Some(key)) => {
            save_image_file(key);
            COPIED_WITH_FILE
        }
        _ => COPIED,
    }
}

pub fn start_send((post, has_video): (Post, bool), toasts: Toasts) {
    copy_to_clipboard(&post.words.build_text());
    spawn(async move {
        toasts.show(IconName::CircleCheck, send_to_place(&post, has_video).await);
    });
}
