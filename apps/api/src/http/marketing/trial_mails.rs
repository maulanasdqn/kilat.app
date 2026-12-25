use chrono::{DateTime, Utc};
use kilat_core::application::first_mail::LONG_DAYS;
use kilat_core::application::trial_mail::TrialLetter;
use kilat_core::domain::account::Person;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::credit::{OwnedPeriod, PlanKind};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::marketing::Ad;
use kilat_core::domain::media::PictureSize;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_plan::parse_zone;
use kilat_core::domain::shop::ShopReader;
use uuid::Uuid;

use super::billing::{get_credits, get_service};
use super::brand_ads::{load_fitting, load_taste};
use super::post_letters::{build_letter, is_morning, take_mail_turns};
use super::trial_moment::TrialMoment;
use crate::http::brand_room::find_first_brand;
use crate::http::AppState;

const TURN_SECONDS: u64 = 600;
const MAX_PICTURES: usize = 3;

struct TrialTurn<'a> {
    moment: TrialMoment,
    row: &'a OwnedPeriod,
    now: DateTime<Utc>,
    brand_id: Uuid,
    brand: BrandProfile,
    posts: Vec<Post>,
}

async fn load_turn<'a>(
    state: &AppState,
    (moment, row, now): (TrialMoment, &'a OwnedPeriod, DateTime<Utc>),
) -> Result<Option<TrialTurn<'a>>, DomainError> {
    let brand_id = find_first_brand(state, row.workspace_id).await?;
    let brand = state.marketing.brands.find_brand(brand_id).await?;
    let must_wait = moment.must_wait_morning() && brand.time_zone.is_some();
    let slots = &state.marketing.brand_state.searches;
    if must_wait && !is_morning(&brand, now) || slots.count_slots(&moment.build_key(row)).await? > 0
    {
        return Ok(None);
    }
    if get_service(state)?
        .load_open(row.workspace_id)
        .await?
        .is_some()
    {
        return Ok(None);
    }
    let service = state.marketing.posts.find_service()?;
    let mut posts = service.posts.list_posts(brand_id).await?;
    if moment != TrialMoment::FirstDay {
        posts.retain(|post| post.state == PostState::Ready);
    }
    let turn = TrialTurn {
        moment,
        row,
        now,
        brand_id,
        brand,
        posts,
    };
    Ok(Some(turn).filter(|turn| moment.has_right_posts(turn.posts.len())))
}

async fn find_near_ad(state: &AppState, workspace_id: Uuid) -> Result<Option<Ad>, DomainError> {
    let reader = ShopReader {
        catalog_id: state.accounts.find_catalog_id()?,
        workspace_id,
    };
    let taste = load_taste(state, reader).await.map_err(|error| error.0)?;
    let rows = load_fitting(state, reader.catalog_id, &taste).await;
    let mut ads: Vec<Ad> = rows
        .map_err(|error| error.0)?
        .into_iter()
        .map(|row| row.ad)
        .filter(|ad| !ad.is_stopped)
        .collect();
    let long = ads.iter().position(|ad| ad.days_running >= Some(LONG_DAYS));
    Ok((!ads.is_empty()).then(|| ads.swap_remove(long.unwrap_or_default())))
}

async fn build_first_mail(
    state: &AppState,
    (person, turn): (&Person, &TrialTurn<'_>),
) -> Result<Option<Mail>, DomainError> {
    let letter = build_letter(state, (person, turn.brand.clone()), MailKind::Trial).await?;
    if letter.brand.is_empty() {
        return Ok(Some(letter.build_start_mail()));
    }
    let ad = find_near_ad(state, turn.brand_id).await?;
    Ok(ad.map(|ad| letter.build_first_mail(turn.brand_id, &ad)))
}

async fn build_trial_mail(
    state: &AppState,
    (person, turn): (&Person, &TrialTurn<'_>),
) -> Result<Option<Mail>, DomainError> {
    let (credits, service) = (get_credits(state)?, get_service(state)?);
    let Some(offer) = service.prices.get_offer(PlanKind::Starter) else {
        return Ok(None);
    };
    let zone = turn
        .brand
        .time_zone
        .as_deref()
        .map(parse_zone)
        .transpose()?;
    let letter = build_letter(state, (person, turn.brand.clone()), MailKind::Trial).await?;
    let trial = TrialLetter {
        letter: &letter,
        zone: zone.unwrap_or_default(),
        posts: turn.posts.len(),
        offer,
        currency: &service.prices.currency,
        post_credits: credits.rules.post,
    };
    if turn.moment == TrialMoment::BeforeEnd {
        return Ok(Some(trial.build_mail(&turn.row.period, turn.now)));
    }
    let posts = turn.posts.iter();
    let pictures = posts.filter_map(|post| letter.find_picture(post, PictureSize::Square));
    let pictures = pictures.take(MAX_PICTURES).collect();
    Ok(Some(trial.build_end_mail(pictures)))
}

async fn send_trial_mail(state: &AppState, turn: &TrialTurn<'_>) -> Result<(), DomainError> {
    let mails = &state.accounts.mails;
    let mut people = mails.list_bill_readers(turn.row.workspace_id).await?;
    people.retain(|person| person.can_get_mail(MailKind::Trial));
    if turn.moment == TrialMoment::AfterEnd {
        people = take_mail_turns(state, (people, turn.now)).await?;
    }
    let slots = &state.marketing.brand_state.searches;
    let key = turn.moment.build_key(turn.row);
    if people.is_empty() || !slots.try_take_slot(&key, 1).await? {
        return Ok(());
    }
    for person in &people {
        let mail = if turn.moment == TrialMoment::FirstDay {
            build_first_mail(state, (person, turn)).await?
        } else {
            build_trial_mail(state, (person, turn)).await?
        };
        if let Some(mail) = mail {
            state.accounts.service.send_mail(&mail).await?;
        }
    }
    Ok(())
}

async fn send_moment_mails(
    state: &AppState,
    moment: TrialMoment,
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let credits = get_credits(state)?;
    let span = moment.build_span(&credits.rules, now);
    for row in credits.repository.list_trials(span).await? {
        let sent = match load_turn(state, (moment, &row, now)).await {
            Ok(Some(turn)) => send_trial_mail(state, &turn).await,
            Ok(None) => Ok(()),
            Err(error) => Err(error),
        };
        if let Err(error) = sent {
            tracing::error!(id = %row.workspace_id, %error, "An email about a trial was not sent.");
        }
    }
    Ok(())
}

pub async fn send_end_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    if get_service(state).is_err() {
        return Ok(());
    }
    send_moment_mails(state, TrialMoment::AfterEnd, now).await
}

pub async fn send_trial_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    for moment in TrialMoment::ALL {
        send_moment_mails(state, moment, now).await?;
    }
    Ok(())
}

pub async fn run_trial_mails(state: &AppState) {
    if !state.accounts.has_mail || get_service(state).is_err() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_trial_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about trials did not start.");
        }
    }
}
