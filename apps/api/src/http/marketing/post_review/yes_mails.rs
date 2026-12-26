use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};
use kilat_core::application::post_mail::Letter;
use kilat_core::application::yes_mail::YesAnswer;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_plan::PlanTurn;
use kilat_core::domain::post_yes::YesStep;
use kilat_core::domain::team::TeamPerson;
use kilat_core::domain::yes_news::{list_ready_news, NewsKey, YesNews};
use uuid::Uuid;

use super::super::post_letters::build_letter;
use super::readers::AskNews;
use super::yes::find_owner;
use crate::http::AppState;

const SECOND_HOURS: i64 = 3;

pub async fn load_letter(
    state: &AppState,
    (person_id, workspace_id): (Uuid, Uuid),
) -> Result<Option<Letter>, DomainError> {
    let found = state.accounts.mails.find_mail_person(person_id).await?;
    let Some(person) = found.filter(|person| person.can_get_mail(MailKind::Due)) else {
        return Ok(None);
    };
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let letter = build_letter(state, (&person, brand), MailKind::Due).await?;
    Ok(Some(letter))
}

pub async fn send_yes_mail(
    state: &AppState,
    (person_id, mail): (Uuid, Mail),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    state.accounts.service.send_mail(&mail).await?;
    state.accounts.mails.save_post_mail(person_id, now).await
}

fn format_readers(posts: &[Post], owner: &str) -> String {
    let mut names: Vec<&str> = Vec::new();
    for post in posts {
        let name = post.find_yes_guest().unwrap_or(owner);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(" and ")
}

async fn send_answer(
    state: &AppState,
    (key, people): (NewsKey, &[TeamPerson]),
    (posts, now): (&[Post], DateTime<Utc>),
) -> Result<(), DomainError> {
    let mut team = people.iter();
    let maker = team.find(|person| Some(person.id) == key.person_id);
    let (Some(maker), Some(owner)) = (maker, find_owner(people)) else {
        return Ok(());
    };
    if maker.id == owner.id && posts.iter().all(|post| post.find_yes_guest().is_none()) {
        return Ok(());
    }
    let Some(letter) = load_letter(state, (maker.id, key.workspace_id)).await? else {
        return Ok(());
    };
    let answer = YesAnswer {
        posts,
        reader: &format_readers(posts, &owner.email),
        step: key.step,
    };
    let mail = letter.build_answer_mail(&answer, now);
    send_yes_mail(state, (maker.id, mail), now).await
}

async fn send_news(
    state: &AppState,
    (key, rows): (NewsKey, Vec<YesNews>),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let store = &state.marketing.posts.find_service()?.posts;
    let people = state.accounts.service.list_team(key.workspace_id).await?;
    let mut posts = Vec::new();
    for row in rows {
        if store.take_yes_news(&row).await? {
            posts.push(row.owned.post);
        }
    }
    if posts.is_empty() {
        return Ok(());
    }
    posts.sort_by_key(|post| post.plan.as_ref().map(|plan| plan.goes_out_at));
    if key.step == YesStep::Waits {
        let news = AskNews {
            workspace_id: key.workspace_id,
            people: &people,
            posts: &posts,
            is_second: false,
        };
        return news.send_to_all(state, now).await;
    }
    send_answer(state, (key, &people), (&posts, now)).await
}

async fn send_second_asks(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let store = &state.marketing.posts.find_service()?.posts;
    let until = now + Duration::hours(SECOND_HOURS);
    let mut brands: BTreeMap<Uuid, Vec<Post>> = BTreeMap::new();
    for owned in store.take_due(PlanTurn::AskAgain, (now, until)).await? {
        let posts = brands.entry(owned.workspace_id).or_default();
        posts.push(owned.post);
    }
    for (id, posts) in brands {
        let news = AskNews {
            workspace_id: id,
            people: &state.accounts.service.list_team(id).await?,
            posts: &posts,
            is_second: true,
        };
        if let Err(error) = news.send_to_all(state, now).await {
            tracing::error!(%id, %error, "The second email for a yes was not sent.");
        }
    }
    Ok(())
}

pub async fn send_yes_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let store = &state.marketing.posts.find_service()?.posts;
    let news = store.list_yes_news().await?;
    for (key, rows) in list_ready_news(news, now) {
        if let Err(error) = send_news(state, (key, rows), now).await {
            tracing::error!(id = %key.workspace_id, %error, "An email about a yes was not sent.");
        }
    }
    send_second_asks(state, now).await
}
