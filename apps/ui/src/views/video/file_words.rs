use crate::api::video_types::FileState;
use crate::api::video_types::FileWords;
use crate::api::video_types::VideoFile;

const MINUTE: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileAction {
    Make,
    Wait,
    Watch,
}

pub fn find_file_action(file: Option<&VideoFile>) -> FileAction {
    match file {
        Some(file) if file.state.is_open() => FileAction::Wait,
        Some(file) if file.is_current => FileAction::Watch,
        _ => FileAction::Make,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoChoice {
    pub title: &'static str,
    pub label: &'static str,
    pub send_label: &'static str,
    pub has_new_file: bool,
}

pub fn find_video_choice(file: &VideoFile) -> Option<VideoChoice> {
    let send_label = if file.has_file {
        "Send the old video"
    } else {
        "Send the photo"
    };
    let (title, label) = match file.state {
        FileState::Waiting | FileState::Running => {
            ("kilat makes your video now", "See when it is ready")
        }
        FileState::Failed => ("Your new video did not work", "Look at the problem"),
        FileState::Ready if file.words == FileWords::Old => {
            return Some(VideoChoice {
                title: "This video has the words from before",
                label: "Make it again",
                send_label: "Send it like this",
                has_new_file: false,
            });
        }
        FileState::Ready => return None,
    };
    Some(VideoChoice {
        title,
        label,
        send_label,
        has_new_file: true,
    })
}

pub fn format_video_link(file: Option<&VideoFile>) -> &'static str {
    match file {
        Some(file) if file.state.is_open() => "See when your video is ready",
        Some(file) if file.has_file => "Watch my video",
        _ => "Make a video",
    }
}

pub fn format_time_left(seconds: Option<u32>) -> String {
    match seconds.unwrap_or_default().div_ceil(MINUTE) {
        0 | 1 => "Less than a minute left".to_string(),
        count => format!("About {count} minutes left"),
    }
}

pub fn format_wait(file: &VideoFile) -> String {
    let time = format_time_left(file.seconds_left);
    let end = if file.can_mail {
        "You can close kilat, and we send you an email"
    } else {
        "You can close kilat. Your video waits on Home"
    };
    format!("{time}. {end}")
}

pub fn list_steps(state: FileState) -> [(&'static str, &'static str); 2] {
    let (first, second) = match state {
        FileState::Waiting => ("Now", "Next"),
        FileState::Running => ("Done", "Now"),
        _ => ("Done", "Done"),
    };
    [
        ("Your place in the line", first),
        ("Your photos and your words", second),
    ]
}

#[cfg(test)]
#[path = "file_words_tests.rs"]
mod tests;
