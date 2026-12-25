use crate::domain::moved_work::{MovedWork, WorkPart, WorkType};
use crate::domain::old_draft::OldDraft;
use crate::domain::old_script::read_script;
use crate::domain::post::{PostWords, MAX_LINE};
use crate::domain::post_plan::PostPlace;

const PARAGRAPH: &str = "\n\n";
const THREAD_LINE: &str = "---";
const AI_LINE: &str = "Made with AI";

fn split_thread(text: &str) -> Vec<WorkPart> {
    let mut parts = vec![Vec::new()];
    for line in text.lines() {
        if line.trim() == THREAD_LINE {
            parts.push(Vec::new());
        } else if let Some(part) = parts.last_mut() {
            part.push(line);
        }
    }
    let parts = parts.into_iter().map(|lines| lines.join("\n"));
    let parts = parts.filter(|text| !text.trim().is_empty());
    let parts = parts.map(|text| WorkPart {
        title: String::new(),
        text: text.trim().to_string(),
    });
    parts.collect()
}

pub fn list_parts(draft: &OldDraft) -> Vec<WorkPart> {
    if draft.kind.is_video() {
        return read_script(&draft.text).scenes;
    }
    if !draft.slides.is_empty() {
        return draft.slides.clone();
    }
    let parts = split_thread(&draft.text);
    if draft.kind.find_place() == Some(PostPlace::X) && parts.len() > 1 {
        return parts;
    }
    Vec::new()
}

fn split_words(text: &str) -> PostWords {
    let text = text.trim();
    let (first, rest) = text.split_once(PARAGRAPH).unwrap_or((text, ""));
    let is_line = first.lines().count() == 1 && first.chars().count() <= MAX_LINE;
    let (first_line, text) = if is_line { (first, rest) } else { ("", text) };
    PostWords {
        first_line: first_line.trim().to_string(),
        text: text.trim().to_string(),
        last_line: String::new(),
    }
}

fn build_caption(draft: &OldDraft) -> PostWords {
    let own = draft.title.trim().to_string();
    let (title, text) = if draft.kind.is_video() {
        let script = read_script(&draft.text);
        (script.title.unwrap_or(own), script.description)
    } else {
        let first = draft.slides.first().map(|slide| slide.text.trim());
        let text = Some(draft.text.trim()).filter(|text| !text.is_empty());
        (own, text.or(first).unwrap_or_default().to_string())
    };
    let ai_line = draft.is_ai_made.then_some(AI_LINE);
    let lines = ai_line.into_iter().chain([text.as_str()]);
    let lines: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
    PostWords {
        first_line: title,
        text: lines.join(PARAGRAPH),
        last_line: String::new(),
    }
}

pub fn build_words(draft: &OldDraft, work: &MovedWork) -> PostWords {
    if !work.is_fixed {
        return split_words(&draft.text);
    }
    if draft.kind.is_video() || draft.kind == WorkType::Carousel {
        return build_caption(draft);
    }
    let is_thread = draft.kind.find_place() == Some(PostPlace::X) && work.parts.len() > 1;
    let parts = work.parts.iter().map(|part| part.text.as_str());
    let text = if is_thread {
        parts.collect::<Vec<_>>().join(PARAGRAPH)
    } else {
        draft.text.trim().to_string()
    };
    PostWords {
        text,
        ..PostWords::default()
    }
}
