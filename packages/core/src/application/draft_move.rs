use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::account_move::build_person_id;
use crate::domain::moved_work::{MovedWork, WorkFile, WorkPart};
use crate::domain::old_account::OldWorkspace;
use crate::domain::old_draft::{OldDraft, OldPost};
use crate::domain::post::{Post, PostProduct, PostState, PostWords, MAX_LINE, MAX_TEXT};
use crate::domain::post_language::find_post_language;
use crate::domain::post_plan::{PostPlace, PostPlan, PostedPlace};

const PARAGRAPH: &str = "\n\n";
const THREAD_LINE: &str = "---";

pub type MovedFiles = HashMap<String, WorkFile>;

type PlannedTurn = (DateTime<Utc>, Vec<PostPlace>, Option<Uuid>);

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

fn list_parts(draft: &OldDraft) -> Vec<WorkPart> {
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

fn build_words(draft: &OldDraft, is_fixed: bool) -> PostWords {
    if !is_fixed {
        return split_words(&draft.text);
    }
    let text = draft.text.trim().to_string();
    if !draft.kind.has_caption() {
        return PostWords {
            text,
            ..PostWords::default()
        };
    }
    let first_slide = draft.slides.first().map(|slide| slide.text.clone());
    let slide_text = first_slide.filter(|_| text.is_empty());
    PostWords {
        first_line: draft.title.trim().to_string(),
        text: slide_text.unwrap_or(text),
        last_line: String::new(),
    }
}

fn list_turns(old: &OldWorkspace, draft: &OldDraft) -> Vec<PlannedTurn> {
    let people = old.list_open_people();
    let find_person = |post: &OldPost| {
        let id = post.planned_by.as_ref()?;
        let is_open = people.iter().any(|person| person.id == *id);
        is_open.then(|| build_person_id(id))
    };
    let mut turns: Vec<PlannedTurn> = Vec::new();
    for post in draft.list_planned() {
        let Some(place) = post.find_place() else {
            continue;
        };
        let is_free = |turn: &&mut PlannedTurn| turn.0 == post.at && !turn.1.contains(&place);
        match turns.iter_mut().find(is_free) {
            Some(turn) => turn.1.push(place),
            None => turns.push((post.at, vec![place], find_person(post))),
        }
    }
    turns.sort_by_key(|turn| turn.0);
    turns
}

fn build_plan(old: &OldWorkspace, (goes_out_at, places, planned_by): PlannedTurn) -> PostPlan {
    PostPlan {
        places,
        goes_out_at,
        time_zone: old.time_zone.clone(),
        planned_by,
        can_remind: planned_by.is_some(),
        is_half_day: false,
    }
}

fn list_posted(draft: &OldDraft) -> Vec<PostedPlace> {
    let out = draft.posts.iter().filter(|post| post.is_out);
    let rows = out.filter_map(|post| {
        Some(PostedPlace {
            place: post.find_place()?,
            posted_at: post.at,
        })
    });
    rows.collect()
}

fn build_work(draft: &OldDraft, files: &MovedFiles) -> MovedWork {
    let parts = list_parts(draft);
    let is_long = draft.text.trim().chars().count() > MAX_TEXT;
    let files = draft.files.iter().filter_map(|key| files.get(key));
    MovedWork {
        kind: draft.kind,
        is_fixed: draft.kind.find_place().is_none() || !parts.is_empty() || is_long,
        parts,
        files: files.cloned().collect(),
        copy_of: None,
    }
}

fn build_first_post(old: &OldWorkspace, (draft, files): (&OldDraft, &MovedFiles)) -> Post {
    let work = build_work(draft, files);
    let picture = work.files.iter().find(|file| file.is_picture());
    let posted = list_posted(draft);
    let out = draft.posts.iter().filter(|post| post.is_out);
    let last_out = out.map(|post| post.at).max();
    let language = old.brand.as_ref().map(|brand| brand.language.as_str());
    Post {
        id: draft.id,
        product: PostProduct {
            title: draft.title.clone(),
            image_key: picture.map(|file| file.key.clone()),
            ..PostProduct::default()
        },
        language: find_post_language(&[], language).to_string(),
        state: PostState::Ready,
        words: build_words(draft, work.is_fixed),
        started_at: draft.created_at,
        used_at: last_out.filter(|_| posted.is_empty()),
        posted,
        moved: Some(work),
        created_at: draft.created_at,
        ..Post::default()
    }
}

fn build_copy(first: &Post, (place, plan): (usize, PostPlan)) -> Post {
    let name = format!("{} {place}", plan.goes_out_at.timestamp());
    let moved = first.moved.clone().map(|work| MovedWork {
        copy_of: Some(first.id),
        ..work
    });
    Post {
        id: Uuid::new_v5(&first.id, name.as_bytes()),
        plan: Some(plan),
        posted: Vec::new(),
        used_at: None,
        moved,
        ..first.clone()
    }
}

pub fn build_moved_posts(old: &OldWorkspace, files: &MovedFiles) -> Vec<Post> {
    let mut posts = Vec::new();
    for draft in &old.drafts {
        let first = build_first_post(old, (draft, files));
        let turns = list_turns(old, draft).into_iter();
        let mut plans = turns.map(|turn| build_plan(old, turn));
        let plan = plans.next();
        let copies: Vec<Post> = plans
            .enumerate()
            .map(|turn| build_copy(&first, turn))
            .collect();
        posts.push(Post { plan, ..first });
        posts.extend(copies);
    }
    posts
}

#[cfg(test)]
#[path = "draft_move_tests.rs"]
mod tests;
