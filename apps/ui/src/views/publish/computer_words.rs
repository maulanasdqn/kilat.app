use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::clock::format_clock;
use crate::views::publish::computer_open::NamedFile;

const WORDS_IN_NAME: usize = 3;
const VIDEO_END: &str = ".mp4";

pub fn find_site(place: PostPlace) -> &'static str {
    match place {
        PostPlace::Instagram => "https://www.instagram.com/",
        PostPlace::Facebook => "https://www.facebook.com/",
        PostPlace::Tiktok => "https://www.tiktok.com/tiktokstudio/upload",
        PostPlace::Linkedin => "https://www.linkedin.com/feed/",
        PostPlace::X => "https://x.com/compose/post",
        PostPlace::Threads => "https://www.threads.com/",
        PostPlace::Wordpress => "https://wordpress.com/post",
    }
}

pub fn format_first_step(place: PostPlace) -> String {
    let name = place.get_name();
    match place {
        PostPlace::Instagram => format!("Click Create on {name}"),
        PostPlace::Facebook => format!("Click “What’s on your mind?” on {name}"),
        PostPlace::Linkedin => format!("Click “Start a post” on {name}"),
        PostPlace::Tiktok => format!("Start an upload on {name}"),
        _ => format!("Start a new post on {name}"),
    }
}

fn format_part(text: &str, count: usize) -> String {
    let letters = text.to_lowercase();
    let letters = letters.replace(['\'', '’'], "");
    let words = letters.split(|letter: char| !letter.is_alphanumeric());
    let words = words.filter(|word| !word.is_empty()).take(count);
    let words: Vec<&str> = words.collect();
    words.join("-")
}

pub fn build_files(paths: &[String], (ends, name): (&[String], &str)) -> Vec<NamedFile> {
    let rows = paths.iter().enumerate();
    let files = rows.map(|(place, path)| {
        let count = if paths.len() > 1 {
            format!("-{}", place + 1)
        } else {
            String::new()
        };
        let end = ends.get(place).filter(|end| !end.is_empty());
        let end = end.map(|end| format!(".{end}")).unwrap_or_default();
        (path.clone(), format!("{name}{count}{end}"))
    });
    files.collect()
}

pub fn build_file_name(brand: &str, post: &Post) -> String {
    let first = post.words.build_text();
    let parts = [format_part(brand, 1), format_part(&first, WORDS_IN_NAME)];
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    if parts.is_empty() {
        "kilat-post".to_string()
    } else {
        parts.join("-")
    }
}

pub fn has_video_file(files: &[NamedFile]) -> bool {
    files.iter().any(|(_, name)| name.ends_with(VIDEO_END))
}

pub fn format_file_kind(files: &[NamedFile]) -> String {
    match files.len() {
        _ if has_video_file(files) => "the video".to_string(),
        0 | 1 => "the picture".to_string(),
        count => format!("the {count} pictures"),
    }
}

pub fn format_file_place(files: &[NamedFile]) -> String {
    match files {
        [] => String::new(),
        [(_, name)] => format!("{name}, in your downloads"),
        [(_, first), .., (_, last)] => format!("{first} to {last}, in your downloads"),
    }
}

pub fn format_open_help(kind: &str, has_files: bool) -> String {
    if has_files {
        format!("kilat copies your words, and saves {kind} in your downloads")
    } else {
        "kilat copies your words".to_string()
    }
}

pub fn format_planned_line(post: &Post) -> String {
    let time = post.plan_time.as_ref();
    let when = time.map(|time| format!("Planned for {} at {}", time.day, format_clock(&time.time)));
    when.unwrap_or_default()
}

pub fn has_only_videos(place: PostPlace) -> bool {
    place == PostPlace::Tiktok
}

#[cfg(test)]
#[path = "computer_words_tests.rs"]
mod tests;
