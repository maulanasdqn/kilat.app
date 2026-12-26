use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{delete, post};
use axum::Router;
use chrono::Utc;
use kilat_core::domain::account::build_email_key;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::validation::validate_email;
use kilat_core::domain::yes_guest::{GuestDraft, GuestEnd, YesGuest, MAX_GUESTS};
use kilat_core::domain::yes_rule::YesRule;
use uuid::Uuid;

use super::access::load_signed_in;
use super::account_requests::EmailRequest;
use super::error::ApiResult;
use super::marketing::post_review::readers::{list_asked_posts, AskNews};
use super::marketing::post_review::rule::start_yes_rule;
use super::team::validate_owner;
use super::valid_json::ValidJson;
use super::AppState;

const MAIL_FIRST: &str = "The server has no mail service. Set it before you add this person.";
const CONFIRM_FIRST: &str = "Confirm your email before you add this person.";

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/team/guests", post(save_guest))
        .route("/account/team/guests/{id}", delete(delete_guest))
}

fn validate_end(end: GuestEnd, email: &str) -> Result<(), DomainError> {
    let text = match end {
        GuestEnd::Saved => return Ok(()),
        GuestEnd::Known => format!("{email} is in your team now."),
        GuestEnd::Full => format!("{MAX_GUESTS} people can say yes by email for one brand."),
    };
    Err(DomainError::InvalidInput(text))
}

async fn has_editor(state: &AppState, workspace_id: Uuid) -> Result<bool, DomainError> {
    let people = state.accounts.service.list_team(workspace_id).await?;
    Ok(people.len() > 1)
}

async fn save_first_rule(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let rule = YesRule::find_first(has_editor(state, workspace_id).await?);
    start_yes_rule(state, (workspace_id, rule)).await
}

async fn save_last_rule(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let brands = &state.marketing.brands;
    let old = brands.find_brand(workspace_id).await?.yes_rule;
    let rule = old.find_last(has_editor(state, workspace_id).await?);
    if rule != old {
        brands.save_yes_rule(workspace_id, rule).await?;
    }
    Ok(())
}

async fn send_open_posts(
    state: &AppState,
    (workspace_id, guest): (Uuid, &YesGuest),
) -> Result<(), DomainError> {
    let news = state.marketing.posts.find_service()?.posts.list_yes_news();
    let news = news.await?;
    let mut posts = list_asked_posts(state, workspace_id).await?;
    posts.retain(|post| !news.iter().any(|row| row.owned.post.id == post.id));
    if posts.is_empty() {
        return Ok(());
    }
    let news = AskNews {
        workspace_id,
        people: &state.accounts.service.list_team(workspace_id).await?,
        posts: &posts,
        is_second: false,
    };
    news.send_to_guest(state, (guest, Utc::now())).await
}

#[utoipa::path(post, path = "/api/v1/account/team/guests", tag = "Account", request_body = EmailRequest,
    responses((status = 201, description = "This person says yes or no by email, with no account. After the first person, the posts wait for a yes"),
              (status = 400, description = "Not an email, or the person is in the team"), (status = 403)))]
pub async fn save_guest(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<EmailRequest>,
) -> ApiResult<StatusCode> {
    let signed_in = load_signed_in(&headers, &state).await?;
    validate_owner(&signed_in)?;
    if !state.accounts.has_mail {
        return Err(DomainError::NotConfigured(MAIL_FIRST.to_string()).into());
    }
    if !signed_in.person.is_confirmed() {
        return Err(DomainError::Forbidden(CONFIRM_FIRST.to_string()).into());
    }
    let email = build_email_key(&body.email);
    validate_email(&email)?;
    state.accounts.take_try(&headers, &email)?;
    let (workspace_id, guests) = (signed_in.tenant.id, &state.accounts.guests);
    let draft = GuestDraft {
        id: Uuid::new_v4(),
        workspace_id,
        sender_id: signed_in.person.id,
        email,
    };
    let is_first = guests.list_guests(workspace_id).await?.is_empty();
    let end = guests.save_guest(&draft, MAX_GUESTS).await?;
    validate_end(end, &draft.email)?;
    let guest = YesGuest {
        id: draft.id,
        email: draft.email,
        is_stopped: false,
    };
    if let Err(error) = send_open_posts(&state, (workspace_id, &guest)).await {
        tracing::error!(id = %guest.id, %error, "A new guest did not get the open posts.");
    }
    if is_first {
        save_first_rule(&state, workspace_id).await?;
    }
    Ok(StatusCode::CREATED)
}

#[utoipa::path(delete, path = "/api/v1/account/team/guests/{id}", tag = "Account",
    params(("id" = Uuid, Path, description = "Guest ID")),
    responses((status = 204, description = "The links in the emails of this person do not work now"), (status = 403)))]
pub async fn delete_guest(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let signed_in = load_signed_in(&headers, &state).await?;
    validate_owner(&signed_in)?;
    let (workspace_id, guests) = (signed_in.tenant.id, &state.accounts.guests);
    guests.delete_guest(workspace_id, id).await?;
    if guests.list_guests(workspace_id).await?.is_empty() {
        save_last_rule(&state, workspace_id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
