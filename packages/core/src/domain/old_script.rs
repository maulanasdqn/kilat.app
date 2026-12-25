use super::moved_work::WorkPart;

const TITLE_MARK: &str = "# ";
const HEADING_MARK: &str = "##";
const DESCRIPTION_LINE: &str = "## Description";
const SCREEN_MARK: char = '|';

#[derive(Debug, Default, PartialEq, Eq)]
pub struct OldScript {
    pub title: Option<String>,
    pub scenes: Vec<WorkPart>,
    pub description: String,
}

fn build_scene(title: &str, text: &str) -> WorkPart {
    WorkPart {
        title: title.trim().to_string(),
        text: text.trim().to_string(),
    }
}

fn split_description(script: &str) -> (&str, &str) {
    let found = script.rfind(DESCRIPTION_LINE);
    found.map_or((script, ""), |place| {
        let (scenes, rest) = script.split_at(place);
        (scenes, rest.trim_start_matches(DESCRIPTION_LINE).trim())
    })
}

pub fn read_script(script: &str) -> OldScript {
    let (body, description) = split_description(script);
    let mut read = OldScript::default();
    for line in body.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(title) = line.strip_prefix(TITLE_MARK) {
            read.title = Some(title.trim().to_string());
        } else if line.starts_with(HEADING_MARK) {
            read.scenes
                .push(build_scene(line.trim_start_matches('#'), ""));
        } else {
            let (screen, voice) = line.split_once(SCREEN_MARK).unwrap_or(("", line));
            read.scenes.push(build_scene(screen, voice));
        }
    }
    let title = read.title.as_deref().unwrap_or_default();
    let rest = description.strip_prefix(title).unwrap_or(description);
    read.description = rest.trim().to_string();
    read
}

#[cfg(test)]
#[path = "old_script_tests.rs"]
mod tests;
