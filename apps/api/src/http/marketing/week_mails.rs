use chrono::{DateTime, Datelike, NaiveDate, Utc, Weekday};
use kilat_core::domain::ad_fit::AdFit;
use kilat_core::domain::ad_list::{AdFilter, AdSort};
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::brand_taste::BrandTaste;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::{DailyReader, MailKind, WeekTurn};
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::marketing::Ad;
use kilat_core::domain::post_plan::parse_zone;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::week_change::{
    join_keys, list_week_changes, WeekChange, WeekFacts, DAY_STEPS,
};
use uuid::Uuid;

use super::brand_ads::{build_first_page, load_taste};
use super::brand_week::load_rival_news;
use super::plan_end::has_workspace_ads;
use super::post_letters::daily_news::{save_daily_news, take_daily_news, DailyNews};
use super::post_letters::{build_letter, is_morning, list_workspaces};
use super::weekly::results::{find_next_work, load_week_result};
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

pub fn find_monday(brand: &BrandProfile, now: DateTime<Utc>) -> Option<NaiveDate> {
    let zone = brand.time_zone.as_deref().map(parse_zone)?.ok()?;
    let day = now.with_timezone(&zone).date_naive();
    (day.weekday() == Weekday::Mon && is_morning(brand, now)).then_some(day)
}

async fn load_running(
    state: &AppState,
    catalog_id: Uuid,
    taste: &BrandTaste,
) -> Result<Vec<Ad>, DomainError> {
    let fit = AdFit::build_brands(&taste.rivals);
    if fit == AdFit::default() {
        return Ok(Vec::new());
    }
    let mut found: Vec<Ad> = Vec::new();
    for step in DAY_STEPS {
        let filter = AdFilter {
            sort: AdSort::Newest,
            min_days: Some(step),
            fit: Some(fit.clone()),
            ..AdFilter::build_default(build_first_page())
        };
        let repository = &state.marketing.repository;
        let mut page = repository.list_ads(catalog_id, &filter).await?;
        page.items
            .retain(|ad| found.iter().all(|old| old.id != ad.id));
        found.append(&mut page.items);
    }
    Ok(found)
}

async fn load_facts(
    state: &AppState,
    reader: ShopReader,
    (taste, now): (&BrandTaste, DateTime<Utc>),
) -> Result<WeekFacts, DomainError> {
    let shops = &state.marketing.shops;
    let shop_ids = shops.list_tracked_ids(reader.workspace_id).await?;
    Ok(WeekFacts {
        news: load_rival_news(state, reader.catalog_id, taste)
            .await
            .map_err(|error| error.0)?,
        drops: shops.list_price_drops(&shop_ids, now).await?,
        running: load_running(state, reader.catalog_id, taste).await?,
    })
}

async fn load_changes(
    state: &AppState,
    workspace_id: Uuid,
    (now, sent): (DateTime<Utc>, &[String]),
) -> Result<Vec<WeekChange>, DomainError> {
    if !has_workspace_ads(state, workspace_id).await? {
        return Ok(Vec::new());
    }
    let reader = ShopReader {
        catalog_id: state.accounts.find_catalog_id()?,
        workspace_id,
    };
    let taste = load_taste(state, reader).await.map_err(|error| error.0)?;
    let facts = load_facts(state, reader, (&taste, now)).await?;
    Ok(list_week_changes(facts, &taste, sent))
}

struct WeekMail {
    mail: Mail,
    keys: Vec<String>,
    news: Option<DailyNews>,
}

async fn build_mail(
    state: &AppState,
    (reader, brand): (&DailyReader, BrandProfile),
    (workspace_id, now, sent): (Uuid, DateTime<Utc>, Vec<String>),
) -> Result<Option<WeekMail>, DomainError> {
    let person = &reader.person;
    let changes = load_changes(state, workspace_id, (now, &sent)).await?;
    let result = load_week_result(state, workspace_id, (now, &sent)).await?;
    if changes.is_empty() && result.is_none() {
        return Ok(None);
    }
    let member = WorkspaceMember::build_absent(person, workspace_id, state);
    let next = match result {
        Some(_) => find_next_work(state, &member, now).await?,
        None => None,
    };
    let letter = build_letter(state, (person, brand), MailKind::Weekly).await?;
    let mut keys = join_keys(&changes, sent);
    let news = take_daily_news(state, reader, now).await?;
    let needs = news.as_ref().map(|news| (&*news.brands, &*news.cards));
    let needs = needs.map(|news| letter.build_need_parts(news, now));
    let parts = (&*changes, needs.unwrap_or_default());
    let mail = match result {
        Some(result) => {
            let mail = letter.build_result_mail((workspace_id, &result), next.as_ref(), parts);
            keys.insert(0, result.key);
            Some(mail)
        }
        None => letter.build_week_mail(workspace_id, parts),
    };
    Ok(mail.map(|mail| WeekMail { mail, keys, news }))
}

async fn send_week_mail(
    state: &AppState,
    (reader, workspace_id): (&DailyReader, Uuid),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let Some(monday) = find_monday(&brand, now) else {
        return Ok(());
    };
    let person_id = reader.person.id;
    let turn = WeekTurn {
        person_id,
        workspace_id,
        monday,
    };
    let mails = &state.accounts.mails;
    let Some(sent) = mails.take_week_turn(turn).await? else {
        return Ok(());
    };
    let built = build_mail(state, (reader, brand), (workspace_id, now, sent)).await;
    if built.is_err() {
        mails.restore_week_turn(turn).await?;
    }
    let Some(week) = built? else {
        return Ok(());
    };
    state.accounts.service.send_mail(&week.mail).await?;
    if let Some(news) = &week.news {
        save_daily_news(state, (person_id, news), now).await?;
    }
    mails.save_week_keys(turn, &week.keys).await
}

pub async fn send_week_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    for reader in state.accounts.mails.list_weekly_readers().await? {
        for workspace_id in list_workspaces(state, &reader) {
            let id = reader.person.id;
            if let Err(error) = send_week_mail(state, (&reader, workspace_id), now).await {
                tracing::error!(%id, %workspace_id, %error, "A Monday email was not sent.");
            }
        }
    }
    Ok(())
}
