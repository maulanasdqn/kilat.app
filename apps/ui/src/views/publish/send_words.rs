use crate::api::moved_types::WorkFile;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;

const THREAD_HELP: &str =
    "The button below copies the first part. Then copy each next part from the list above";

pub fn count_sent_pictures(post: &Post, place: PostPlace) -> usize {
    let cards = post.list_card_paths(Some(place)).len();
    if cards > 0 {
        return cards;
    }
    let files = post.list_work_files();
    if files.iter().any(WorkFile::is_clip) {
        return 0;
    }
    files
        .len()
        .max(usize::from(post.product.image_key.is_some()))
}

pub fn format_send_help(post: &Post, (has_video, place): (bool, PostPlace)) -> String {
    if post.is_thread() {
        return THREAD_HELP.to_string();
    }
    let has_cards = post.find_carousel().is_some();
    let has_clip = has_video || post.list_work_files().iter().any(WorkFile::is_clip);
    let start = "The button below copies your words";
    match count_sent_pictures(post, place) {
        _ if has_clip && !has_cards => format!("{start} and opens the video"),
        0 => start.to_string(),
        1 => format!("{start} and opens the picture"),
        count => format!("{start} and opens the {count} pictures"),
    }
}

#[cfg(test)]
#[path = "send_words_tests.rs"]
mod tests;
