use chrono::{DateTime, Duration, Timelike, Utc};
use kilat_core::application::daily_mail::BrandPosts;
use kilat_core::application::post_mail::Letter;
use kilat_core::domain::account::Person;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::{DailyReader, DailyTurn, MailKind};
use kilat_core::domain::post_plan::{parse_zone, OwnedPost};
use kilat_core::domain::post_waiting::WaitingPost;
use kilat_core::infrastructure::secret_token::build_secret_token;
use uuid::Uuid;

use super::post_waiting::load_waiting;
use super::trial_mails::send_end_mails;
use crate::http::AppState;

const REST_HOURS: i64 = 20;
const FIRST_HOUR: u32 = 8;
const LAST_HOUR: u32 = 12;
const TURN_SECONDS: u64 = 600;

pub async fn build_letter(
    state: &AppState,
    (person, brand): (&Person, BrandProfile),
    kind: MailKind,
) -> Result<Letter, DomainError> {
    let accounts = &state.accounts;
    let new_key = build_secret_token();
    let key = accounts.mails.save_mail_key(person.id, &new_key).await?;
    let kind = kind.get_name();
    let build_link = |path: &str| accounts.service.build_page_link(path);
    Ok(Letter {
        to: person.email.clone(),
        brand: brand.details.name,
        site_url: build_link(""),
        stop_page: build_link(&format!("/stop-emails?kind={kind}&code={key}")),
        stop_call: build_link(&format!("/api/v1/mails/stop?kind={kind}&key={key}")),
    })
}

pub async fn send_due_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    if owned.post.list_hand_places().is_empty() && !owned.post.has_open_claim() {
        return Ok(());
    }
    let letter = load_due_letter(state, owned).await?;
    match letter.and_then(|letter| letter.build_due_mail(&owned.post, now)) {
        Some(mail) => state.accounts.service.send_mail(&mail).await,
        None => Ok(()),
    }
}

pub async fn send_stopped_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let letter = load_due_letter(state, owned).await?;
    match letter.and_then(|letter| letter.build_stopped_mail(&owned.post, now)) {
        Some(mail) => state.accounts.service.send_mail(&mail).await,
        None => Ok(()),
    }
}

async fn load_due_letter(
    state: &AppState,
    owned: &OwnedPost,
) -> Result<Option<Letter>, DomainError> {
    let plan = owned.post.plan.as_ref();
    let Some(person_id) = plan.and_then(|plan| plan.planned_by) else {
        return Ok(None);
    };
    let found = state.accounts.mails.find_mail_person(person_id).await?;
    let Some(person) = found.filter(|person| person.can_get_mail(MailKind::Due)) else {
        return Ok(None);
    };
    let brand = state.marketing.brands.find_brand(owned.workspace_id);
    let letter = build_letter(state, (&person, brand.await?), MailKind::Due).await?;
    Ok(Some(letter))
}

fn build_daily_turn(now: DateTime<Utc>) -> DailyTurn {
    let since = now - Duration::hours(REST_HOURS);
    DailyTurn { now, since }
}

pub async fn take_mail_turns(
    state: &AppState,
    (people, now): (Vec<Person>, DateTime<Utc>),
) -> Result<Vec<Person>, DomainError> {
    let mut found = Vec::new();
    for person in people {
        let turn = build_daily_turn(now);
        if state
            .accounts
            .mails
            .take_daily_turn(person.id, turn)
            .await?
        {
            found.push(person);
        }
    }
    Ok(found)
}

pub fn is_morning(brand: &BrandProfile, now: DateTime<Utc>) -> bool {
    let zone = brand.time_zone.as_deref().map(parse_zone);
    let Some(Ok(zone)) = zone else {
        return false;
    };
    (FIRST_HOUR..LAST_HOUR).contains(&now.with_timezone(&zone).hour())
}

pub fn list_workspaces(state: &AppState, reader: &DailyReader) -> Vec<Uuid> {
    let team = state.accounts.catalog_id;
    let team = team.filter(|_| state.accounts.is_team(&reader.person));
    team.map_or_else(|| reader.workspace_ids.clone(), |team| vec![team])
}

async fn load_brand_posts(
    state: &AppState,
    brands: Vec<(Uuid, BrandProfile)>,
    now: DateTime<Utc>,
) -> Result<Vec<BrandPosts>, DomainError> {
    let mut found = Vec::new();
    for (workspace_id, brand) in brands {
        let posts = load_waiting(state, workspace_id, now).await?;
        found.push(BrandPosts {
            brand: brand.details.name,
            posts,
        });
    }
    Ok(found)
}

async fn send_daily_mail(
    state: &AppState,
    reader: &DailyReader,
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let (person, mails) = (&reader.person, &state.accounts.mails);
    let mut brands = Vec::new();
    for workspace_id in list_workspaces(state, reader) {
        let brand = state.marketing.brands.find_brand(workspace_id).await?;
        brands.push((workspace_id, brand));
    }
    let mut profiles = brands.iter().map(|(_, brand)| brand);
    let main = profiles.find(|brand| brand.time_zone.is_some());
    let Some(main) = main.filter(|brand| is_morning(brand, now)).cloned() else {
        return Ok(());
    };
    if !mails
        .take_daily_turn(person.id, build_daily_turn(now))
        .await?
    {
        return Ok(());
    }
    let brands = load_brand_posts(state, brands, now).await?;
    let rows = brands.iter().flat_map(|brand| &brand.posts);
    let posts: Vec<String> = rows.map(WaitingPost::build_key).collect();
    if posts == person.mails.daily_posts {
        return Ok(());
    }
    let is_known = |post: &String| person.mails.daily_posts.contains(post);
    let has_news = !posts.iter().all(is_known);
    if has_news {
        let letter = build_letter(state, (person, main), MailKind::Daily).await?;
        if let Some(mail) = letter.build_daily_mail(&brands, now) {
            state.accounts.service.send_mail(&mail).await?;
        }
    }
    mails.save_daily_posts(person.id, &posts).await
}

pub async fn send_daily_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    if let Err(error) = send_end_mails(state, now).await {
        tracing::error!(%error, "The emails after a trial did not start.");
    }
    let since = build_daily_turn(now).since;
    for reader in state.accounts.mails.list_daily_readers(since).await? {
        if let Err(error) = send_daily_mail(state, &reader, now).await {
            tracing::error!(id = %reader.person.id, %error, "A daily email was not sent.");
        }
    }
    Ok(())
}

pub async fn run_daily_mails(state: &AppState) {
    if state.marketing.posts.service.is_none() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_daily_mails(state, Utc::now()).await {
            tracing::error!(%error, "The daily emails did not start.");
        }
    }
}
