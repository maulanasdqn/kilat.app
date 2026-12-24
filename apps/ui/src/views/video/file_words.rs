use crate::api::video_types::FileState;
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
