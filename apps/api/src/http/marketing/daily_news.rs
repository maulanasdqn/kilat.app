use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use kilat_core::application::daily_mail::BrandPosts;
use kilat_core::domain::account::Person;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::due_card::DueCard;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::{DailyReader, MailKind};
use kilat_core::domain::post_plan::parse_zone;
use kilat_core::domain::post_waiting::WaitingPost;
use uuid::Uuid;

use super::super::post_waiting::load_waiting;
use super::{build_daily_turn, is_morning, list_workspaces};
use crate::http::projects::work::load_due_cards;
use crate::http::AppState;

pub struct Morning {
    pub main: BrandProfile,
    pub brands: Vec<(Uuid, BrandProfile)>,
}

pub struct DailyNews {
    pub brands: Vec<BrandPosts>,
    pub cards: Vec<DueCard>,
    pub keys: Vec<String>,
}

impl DailyNews {
    pub fn has_new_work(&self, person: &Person) -> bool {
        let old = &person.mails.daily_posts;
        self.keys.iter().any(|key| !old.contains(key))
    }
}

async fn load_brand_posts(
    state: &AppState,
    (person_id, brands): (Uuid, &[(Uuid, BrandProfile)]),
    now: DateTime<Utc>,
) -> Result<Vec<BrandPosts>, DomainError> {
    let mut found = Vec::new();
    if state.marketing.posts.service.is_none() {
        return Ok(found);
    }
    for (workspace_id, brand) in brands {
        let mut posts = load_waiting(state, (*workspace_id, Some(person_id)), now).await?;
        posts.retain(|row| !row.task.has_role());
        found.push(BrandPosts {
            brand: brand.details.name.clone(),
            posts,
        });
    }
    Ok(found)
}

async fn load_cards(
    state: &AppState,
    (person_id, brands): (Uuid, &[(Uuid, BrandProfile)]),
    moment: (Tz, DateTime<Utc>),
) -> Result<Vec<DueCard>, DomainError> {
    let mut found: Vec<DueCard> = Vec::new();
    for (workspace_id, _) in brands {
        let owned = (*workspace_id, Some(person_id));
        for due in load_due_cards(state, owned, moment).await? {
            if !found.iter().any(|known| known.card.id == due.card.id) {
                found.push(due);
            }
        }
    }
    Ok(found)
}

pub async fn find_morning(
    state: &AppState,
    reader: &DailyReader,
    now: DateTime<Utc>,
) -> Result<Option<Morning>, DomainError> {
    let mut brands = Vec::new();
    for workspace_id in list_workspaces(state, reader) {
        let brand = state.marketing.brands.find_brand(workspace_id).await?;
        brands.push((workspace_id, brand));
    }
    let mut profiles = brands.iter().map(|(_, brand)| brand);
    let main = profiles.find(|brand| brand.time_zone.is_some());
    let main = main.filter(|brand| is_morning(brand, now)).cloned();
    Ok(main.map(|main| Morning { main, brands }))
}

pub async fn load_daily_news(
    state: &AppState,
    (person_id, morning): (Uuid, &Morning),
    now: DateTime<Utc>,
) -> Result<DailyNews, DomainError> {
    let zone = morning.main.time_zone.as_deref();
    let zone = zone.map_or(Ok(Tz::UTC), parse_zone)?;
    let owned = (person_id, morning.brands.as_slice());
    let cards = load_cards(state, owned, (zone, now)).await?;
    let brands = load_brand_posts(state, owned, now).await?;
    let rows = brands.iter().flat_map(|brand| &brand.posts);
    let posts = rows.map(WaitingPost::build_key);
    let keys = posts.chain(cards.iter().map(DueCard::build_key)).collect();
    Ok(DailyNews {
        brands,
        cards,
        keys,
    })
}

pub async fn take_daily_news(
    state: &AppState,
    reader: &DailyReader,
    now: DateTime<Utc>,
) -> Result<Option<DailyNews>, DomainError> {
    let person = &reader.person;
    if !person.can_get_mail(MailKind::Daily) {
        return Ok(None);
    }
    let Some(morning) = find_morning(state, reader, now).await? else {
        return Ok(None);
    };
    let news = load_daily_news(state, (person.id, &morning), now).await?;
    if !news.has_new_work(person) {
        return Ok(None);
    }
    let turn = build_daily_turn(now);
    let is_open = state.accounts.mails.take_daily_turn(person.id, turn);
    Ok(is_open.await?.then_some(news))
}

pub async fn save_daily_news(
    state: &AppState,
    (person_id, news): (Uuid, &DailyNews),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let mails = &state.accounts.mails;
    mails.save_post_mail(person_id, now).await?;
    mails.save_daily_posts(person_id, &news.keys).await
}
