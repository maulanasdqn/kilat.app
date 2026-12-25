use crate::api::moved_types::build_work_path;
use crate::api::moved_types::WorkFile;
use crate::api::post_types::Post;
use crate::api::video_calls::build_file_path;
use crate::browser_media::save_media_file;
use crate::browser_media::send_shared_file;

const COPIED: &str = "The words are copied";
const COPIED_WITH_VIDEO: &str = "The words are copied. The video is in your downloads";
const COPIED_WITH_FILE: &str = "The words are copied. The picture is in your downloads";
const CLOSED_SHEET: &str = "closed";

pub struct SentPost {
    pub text: &'static str,
    pub is_closed: bool,
}

pub async fn send_post(post: &Post, has_video: bool) -> SentPost {
    let key = post.product.image_key.as_deref();
    let picture = key.map(|key| format!("/api/v1/media/{key}"));
    let is_clip = post
        .list_work_files()
        .first()
        .is_some_and(WorkFile::is_clip);
    let (path, saved) = if has_video {
        (Some(build_file_path(&post.id)), COPIED_WITH_VIDEO)
    } else if is_clip {
        (Some(build_work_path(&post.id, 0)), COPIED_WITH_VIDEO)
    } else {
        (picture, COPIED_WITH_FILE)
    };
    let answer = send_shared_file(&post.build_sent_text(), path.as_deref()).await;
    let text = match path.filter(|_| answer.is_empty()) {
        Some(path) => {
            save_media_file(&path);
            saved
        }
        None => COPIED,
    };
    SentPost {
        text,
        is_closed: answer == CLOSED_SHEET,
    }
}
