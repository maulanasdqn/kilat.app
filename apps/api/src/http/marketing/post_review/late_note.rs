use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::Utc;
use kilat_core::application::note_mail::LateNote;
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_yes::{read_wish, YesStep};
use kilat_core::domain::team::{find_owner, TeamPerson};
use serde::Deserialize;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::posts::find_open_post;
use super::yes::validate_owner;
use super::yes_mails::{load_letter, send_yes_mail};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_long_rule;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const NOTE_LIMIT: i64 = 3;
const CHANGED_POST: &str = "This post changed after you opened it. Read it again first.";
const OWN_POST: &str = "You made this post, so there is no person to write to.";
const NOTES_USED: &str = "You sent 3 notes about this post. Write to the person who made it.";
const MAIL_FIRST: &str = "The server has no mail service, so kilat cannot send your note.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NoteRequest {
    pub text: String,
}

add_body_rules! {
    NoteRequest => object().field("text", build_long_rule());
}

fn find_receiver(
    (member, people): (&WorkspaceMember, &[TeamPerson]),
    post: &Post,
) -> Result<TeamPerson, DomainError> {
    let is_guest = member.guest_email.is_some();
    let person = post.find_answer_person(people);
    let person = person.filter(|person| is_guest || person.role != MemberRole::Owner);
    let person = person.cloned();
    person.ok_or_else(|| DomainError::InvalidInput(OWN_POST.to_string()))
}

fn validate_late(member: &WorkspaceMember, post: &Post) -> Result<(), DomainError> {
    let is_answered = matches!(post.find_yes_step(), YesStep::Given | YesStep::Change);
    if is_answered && post.find_yes_guest() != member.guest_email.as_deref() {
        return Ok(());
    }
    Err(DomainError::AlreadyExists(CHANGED_POST.to_string()))
}

async fn take_note(state: &AppState, (id, reader): (Uuid, &str)) -> Result<(), DomainError> {
    let slots = &state.marketing.brand_state.searches;
    let key = format!("post_notes:{id}:{reader}");
    if slots.try_take_slot(&key, NOTE_LIMIT).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(NOTES_USED.to_string()))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/note", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = NoteRequest,
    responses((status = 204, description = "The person who made the post gets the note by email. The note does not stop the post"),
              (status = 400, description = "The note is empty, or this person gets no emails"),
              (status = 409, description = "No different person answered this post")))]
pub async fn send_late_note(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<NoteRequest>,
) -> ApiResult<StatusCode> {
    validate_owner(&member)?;
    if !state.accounts.has_mail {
        return Err(DomainError::NotConfigured(MAIL_FIRST.to_string()).into());
    }
    let post = find_open_post(&state, &member, id).await?;
    validate_late(&member, &post)?;
    let text = read_wish(&body.text)?;
    let team = state.accounts.service.list_team(member.workspace_id);
    let people = team.await?;
    let receiver = find_receiver((&member, &people), &post)?;
    let letter = load_letter(&state, (receiver.id, member.workspace_id)).await?;
    let letter = letter.ok_or_else(|| {
        let email = &receiver.email;
        DomainError::InvalidInput(format!("{email} gets no emails from kilat now."))
    })?;
    let owner = || find_owner(&people).map(|person| person.email.as_str());
    let reader = member.guest_email.as_deref().or_else(owner);
    let reader = reader.unwrap_or_default();
    take_note(&state, (post.id, reader)).await?;
    let note = LateNote {
        post: &post,
        reader,
        text: &text,
    };
    let now = Utc::now();
    let mail = letter.build_note_mail(&note, now);
    send_yes_mail(&state, (receiver.id, mail), now).await?;
    Ok(StatusCode::NO_CONTENT)
}
