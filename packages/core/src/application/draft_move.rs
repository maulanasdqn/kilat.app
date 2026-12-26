use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::account_move::build_person_id;
use super::draft_words::{build_words, list_parts};
use crate::domain::moved_work::{MovedWork, WorkFile};
use crate::domain::old_account::OldWorkspace;
use crate::domain::old_draft::{OldDraft, OldPost};
use crate::domain::post::{Post, PostProduct, PostState, MAX_TEXT};
use crate::domain::post_language::find_post_language;
use crate::domain::post_plan::{OldPlan, PostPlace, PostPlan, PostedPlace};

pub type MovedFiles = HashMap<String, WorkFile>;

type PlannedTurn = (DateTime<Utc>, Vec<PostPlace>, Option<Uuid>);

fn list_turns(old: &OldWorkspace, draft: &OldDraft) -> Vec<PlannedTurn> {
    let people = old.list_open_people();
    let find_person = |post: &OldPost| {
        let id = post.planned_by.as_ref()?;
        let is_open = people.iter().any(|person| person.id == *id);
        is_open.then(|| build_person_id(id))
    };
    let turns = draft.list_turns().into_iter().map(|turn| {
        let first = turn.posts.first();
        let person = first.and_then(|post| find_person(post));
        let places = turn.posts.iter().filter_map(|post| post.find_place());
        (turn.at, places.collect::<Vec<_>>(), person)
    });
    turns.filter(|(_, places, _)| !places.is_empty()).collect()
}

fn build_plan(old: &OldWorkspace, (goes_out_at, places, planned_by): PlannedTurn) -> PostPlan {
    PostPlan {
        places,
        auto_places: Vec::new(),
        goes_out_at,
        time_zone: old.time_zone.clone(),
        planned_by,
        can_remind: planned_by.is_some(),
        is_half_day: false,
        yes: None,
    }
}

fn list_posted(draft: &OldDraft, time_zone: &str) -> Vec<PostedPlace> {
    let out = draft.posts.iter().filter(|post| post.is_out);
    let rows = out.filter_map(|post| {
        let old = OldPlan {
            goes_out_at: post.at,
            time_zone: time_zone.to_string(),
            is_half_day: false,
        };
        Some(PostedPlace {
            from_plan: Some(old),
            ..PostedPlace::new(post.find_place()?, post.at)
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
    let posted = list_posted(draft, &old.time_zone);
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
        words: build_words(draft, &work),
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
