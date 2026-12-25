use crate::api::moved_types::build_work_path;
use crate::api::moved_types::WorkFile;
use crate::api::post_types::Post;
use crate::api::video_calls::build_file_path;
use crate::browser_media::save_media_files;
use crate::browser_media::send_shared_files;

const COPIED: &str = "The words are copied";
const COPIED_WITH_VIDEO: &str = "The words are copied. The video is in your downloads";
const COPIED_WITH_FILE: &str = "The words are copied. The picture is in your downloads";
const COPIED_WITH_FILES: &str = "The words are copied. The pictures are in your downloads";
const CLOSED_SHEET: &str = "closed";

pub struct SentPost {
    pub text: &'static str,
    pub is_closed: bool,
}

fn list_sent_files(post: &Post, has_video: bool) -> (Vec<String>, &'static str) {
    let files = post.list_work_files();
    let clip = files.iter().position(WorkFile::is_clip);
    let key = post.product.image_key.as_deref();
    if has_video {
        return (vec![build_file_path(&post.id)], COPIED_WITH_VIDEO);
    }
    if let Some(place) = clip {
        return (vec![build_work_path(&post.id, place)], COPIED_WITH_VIDEO);
    }
    if files.len() > 1 {
        let paths = (0..files.len()).map(|place| build_work_path(&post.id, place));
        return (paths.collect(), COPIED_WITH_FILES);
    }
    let picture = key.map(|key| format!("/api/v1/media/{key}"));
    (picture.into_iter().collect(), COPIED_WITH_FILE)
}

pub async fn send_post(post: &Post, (text, has_video): (&str, bool)) -> SentPost {
    let (paths, saved) = list_sent_files(post, has_video);
    let answer = send_shared_files(text, &paths).await;
    let text = if paths.is_empty() || !answer.is_empty() {
        COPIED
    } else {
        save_media_files(&paths);
        saved
    };
    SentPost {
        text,
        is_closed: answer == CLOSED_SHEET,
    }
}
