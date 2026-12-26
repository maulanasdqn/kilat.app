use chrono::{DateTime, Duration, Utc};
use kilat_core::application::post_mail::Letter;
use kilat_core::application::yes_mail::YesAsk;
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::post::Post;
use kilat_core::domain::team::TeamPerson;
use kilat_core::domain::yes_guest::{LinkReader, YesGuest, YesLinkDraft};
use kilat_core::domain::yes_rule::YesRule;
use kilat_core::infrastructure::secret_token::{build_secret_token, build_token_hash};
use uuid::Uuid;

use super::super::post_letters::build_letter;
use super::rule::load_yes_rule;
use super::yes::{find_maker, find_owner};
use crate::http::AppState;

const LINK_DAYS: i64 = 60;

pub struct AskNews<'a> {
    pub workspace_id: Uuid,
    pub people: &'a [TeamPerson],
    pub posts: &'a [Post],
    pub is_second: bool,
}

pub async fn list_asked_posts(state: &AppState, id: Uuid) -> Result<Vec<Post>, DomainError> {
    let now = Utc::now();
    let posts = &state.marketing.posts.find_service()?.posts;
    let rows = posts.list_planned(id).await?.into_iter();
    let mut rows: Vec<Post> = rows.map(|post| post.build_current(now)).collect();
    rows.retain(|post| post.is_asked(now));
    rows.sort_by_key(|post| post.plan.as_ref().map(|plan| plan.goes_out_at));
    Ok(rows)
}

pub async fn create_link(
    state: &AppState,
    (workspace_id, reader): (Uuid, LinkReader),
    (email, now): (&str, DateTime<Utc>),
) -> Result<String, DomainError> {
    let code = build_secret_token();
    let draft = YesLinkDraft {
        token_hash: build_token_hash(&code),
        workspace_id,
        reader,
        email: email.to_string(),
        expires_at: now + Duration::days(LINK_DAYS),
    };
    state.accounts.guests.save_yes_link(&draft).await?;
    Ok(code)
}

fn is_changed_post(post: &Post) -> bool {
    let planner = post.plan.as_ref().and_then(|plan| plan.planned_by);
    planner != post.find_maker_id()
}

impl AskNews<'_> {
    async fn send_mail(
        &self,
        state: &AppState,
        (letter, code, sender): (Letter, &str, Option<&str>),
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let mut posts = self.posts.iter();
        let is_change = posts.any(is_changed_post);
        let maker = self
            .posts
            .iter()
            .find_map(|post| find_maker(self.people, post));
        let service = &state.accounts.service;
        let ask = YesAsk {
            posts: self.posts,
            maker: maker.as_ref().map(|person| match (person.role, sender) {
                (MemberRole::Owner, None) => "You",
                _ => person.email.as_str(),
            }),
            is_change,
            is_second: self.is_second,
            link: &service.build_page_link(&format!("/yes?code={code}")),
            sender,
        };
        service.send_mail(&letter.build_ask_mail(&ask, now)).await
    }

    pub async fn send_to_guest(
        &self,
        state: &AppState,
        (guest, now): (&YesGuest, DateTime<Utc>),
    ) -> Result<(), DomainError> {
        let Some(owner) = find_owner(self.people) else {
            return Ok(());
        };
        let reader = (self.workspace_id, LinkReader::Guest(guest.id));
        let code = create_link(state, reader, (&guest.email, now)).await?;
        let brand = state.marketing.brands.find_brand(self.workspace_id).await?;
        let build_link = |path: &str| state.accounts.service.build_page_link(path);
        let letter = Letter {
            to: guest.email.clone(),
            brand: brand.details.name,
            site_url: build_link(""),
            stop_page: build_link(&format!("/stop-emails?kind=yes&code={code}")),
            stop_call: build_link(&format!("/api/v1/yes/stop?code={code}")),
        };
        let sender = Some(owner.email.as_str());
        self.send_mail(state, (letter, &code, sender), now).await
    }

    async fn send_to_owner(&self, state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
        let Some(owner) = find_owner(self.people) else {
            return Ok(());
        };
        let mails = &state.accounts.mails;
        let found = mails.find_mail_person(owner.id).await?;
        let Some(person) = found.filter(|person| person.can_get_mail(MailKind::Due)) else {
            return Ok(());
        };
        let brand = state.marketing.brands.find_brand(self.workspace_id).await?;
        let letter = build_letter(state, (&person, brand), MailKind::Due).await?;
        let reader = (self.workspace_id, LinkReader::Owner(owner.id));
        let code = create_link(state, reader, (&person.email, now)).await?;
        self.send_mail(state, (letter, &code, None), now).await?;
        mails.save_post_mail(owner.id, now).await
    }

    pub async fn send_to_all(
        &self,
        state: &AppState,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let guests = state.accounts.guests.list_guests(self.workspace_id).await?;
        for guest in guests.iter().filter(|guest| !guest.is_stopped) {
            if let Err(error) = self.send_to_guest(state, (guest, now)).await {
                tracing::error!(id = %guest.id, %error, "A guest did not get the email.");
            }
        }
        if load_yes_rule(state, self.workspace_id).await? == YesRule::Guest {
            return Ok(());
        }
        self.send_to_owner(state, now).await
    }
}
