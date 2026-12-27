use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::domain::account::{build_email_key, MemberRole};
use crate::domain::billing::Subscription;
use crate::domain::brand_facts::BrandFacts;
use crate::domain::brand_index::format_name_key;
use crate::domain::brand_profile::{BrandDetails, SetupStep};
use crate::domain::brand_site::find_language;
use crate::domain::country::find_country;
use crate::domain::credit::CreditPeriod;
use crate::domain::left_out::{build_left_out, MOST_PARTS};
use crate::domain::old_account::{MoveNumbers, OldBrand, OldPerson, OldWorkspace, WaitingWork};
use crate::domain::post_language::BrandWriting;
use crate::domain::product_type::build_top_types;

const ID_SPACE: Uuid = Uuid::from_u128(0x6b69_6c61_7400_4d6f_8000_7665_5a48_0001);

#[derive(Debug, Clone, Serialize)]
pub struct MovedPerson {
    pub id: Uuid,
    pub membership_id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub has_second_step: bool,
    pub role: MemberRole,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FollowedName {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MovedWorkspace {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub time_zone: String,
    pub people: Vec<MovedPerson>,
    pub brand: Option<BrandDetails>,
    pub countries: Vec<String>,
    pub writing: Option<BrandWriting>,
    pub follows: Vec<FollowedName>,
    pub period: Option<CreditPeriod>,
    pub subscription: Option<Subscription>,
    pub numbers: MoveNumbers,
    pub waiting: WaitingWork,
}

pub fn build_person_id(old_id: &str) -> Uuid {
    Uuid::new_v5(&ID_SPACE, old_id.as_bytes())
}

fn build_person(old: &OldPerson) -> MovedPerson {
    let id = build_person_id(&old.id);
    MovedPerson {
        id,
        membership_id: Uuid::new_v5(&id, b"membership"),
        email: build_email_key(&old.email),
        password_hash: old.find_password().unwrap_or_default().to_string(),
        has_second_step: old.has_second_step,
        role: old.role,
        confirmed_at: old.is_confirmed.then_some(old.created_at),
        created_at: old.created_at,
    }
}

fn build_brand(old: &OldBrand) -> BrandDetails {
    let texts = [&old.products, &old.topics].into_iter().flatten();
    let texts = texts.chain([&old.about]).map(String::as_str);
    let product_types = build_top_types(texts);
    let is_ready = !old.name.is_empty() && !old.about.is_empty() && !product_types.is_empty();
    let details = BrandDetails {
        step: if is_ready {
            SetupStep::Done
        } else {
            SetupStep::Check
        },
        name: old.name.clone(),
        website: old.website.clone(),
        offer: old.about.clone(),
        buyers: old.buyers.join(". "),
        language: (!old.language.is_empty()).then(|| old.language.clone()),
        tone: old.tone.clone(),
        logo_url: None,
        colors: old.colors.clone(),
        is_service: product_types.is_empty(),
        product_types,
        own_words: old.topics.clone(),
        left_out: build_left_out(&old.left_out)
            .into_iter()
            .take(MOST_PARTS)
            .collect(),
        facts: BrandFacts::default(),
    };
    details.build_clean()
}

fn list_countries(old: &OldBrand) -> Vec<String> {
    let known = old.regions.iter().filter_map(|code| find_country(code));
    let mut codes: Vec<String> = known.map(|country| country.code.to_string()).collect();
    codes.sort();
    codes.dedup();
    codes
}

fn build_old_writing(old: &OldBrand) -> Option<BrandWriting> {
    let language = find_language(&old.language)?.to_string();
    let asked = list_countries(old).into_iter().take(1).collect();
    Some(BrandWriting { language, asked })
}

fn list_follows(old: &OldBrand) -> Vec<FollowedName> {
    let names = old.rivals.iter().map(|name| FollowedName {
        key: format_name_key(name),
        name: name.clone(),
    });
    names
        .filter(|follow| follow.name.chars().any(char::is_alphanumeric))
        .collect()
}

pub fn build_moved(old: &OldWorkspace) -> Option<MovedWorkspace> {
    let people: Vec<MovedPerson> = old
        .list_open_people()
        .into_iter()
        .map(build_person)
        .collect();
    let brand = old.brand.as_ref();
    Some(MovedWorkspace {
        id: old.id,
        email: people.first()?.email.clone(),
        created_at: old.created_at,
        time_zone: old.time_zone.clone(),
        brand: brand.map(build_brand),
        countries: brand.map(list_countries).unwrap_or_default(),
        writing: brand.and_then(build_old_writing),
        follows: brand.map(list_follows).unwrap_or_default(),
        period: old.credits.as_ref().map(|credits| CreditPeriod {
            id: credits.id,
            plan: credits.plan,
            starts_at: credits.starts_at,
            ends_at: credits.ends_at,
            granted: credits.left,
            open_until: old.open_until,
            used_before: (credits.granted - credits.left).max(0),
        }),
        subscription: old.subscription.clone(),
        numbers: old.count_numbers(),
        waiting: old.waiting,
        people,
    })
}

#[cfg(test)]
#[path = "account_move_tests.rs"]
mod tests;
