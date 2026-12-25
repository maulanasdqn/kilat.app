use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::account::MemberRole;
use super::billing::Subscription;
use super::credit::PlanKind;
use super::old_draft::OldDraft;

#[derive(Debug, Clone, Deserialize)]
pub struct OldPerson {
    pub id: String,
    pub email: String,
    pub password_hash: Option<String>,
    pub is_confirmed: bool,
    pub is_closed: bool,
    pub has_second_step: bool,
    #[serde(default)]
    pub role: MemberRole,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct OldBrand {
    pub name: String,
    pub website: Option<String>,
    pub about: String,
    pub products: Vec<String>,
    pub buyers: Vec<String>,
    pub language: String,
    pub tone: String,
    pub colors: Vec<String>,
    pub topics: Vec<String>,
    pub regions: Vec<String>,
    pub rivals: Vec<String>,
    pub logo: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OldCredits {
    pub id: Uuid,
    pub plan: PlanKind,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub left: i64,
    #[serde(default)]
    pub granted: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OldWorkspace {
    pub id: Uuid,
    pub time_zone: String,
    pub created_at: DateTime<Utc>,
    pub people: Vec<OldPerson>,
    pub brand: Option<OldBrand>,
    pub credits: Option<OldCredits>,
    pub subscription: Option<Subscription>,
    pub open_until: Option<DateTime<Utc>>,
    pub waiting: WaitingWork,
    #[serde(default)]
    pub drafts: Vec<OldDraft>,
    #[serde(default)]
    pub archive: Vec<OldDraft>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WaitingWork {
    pub empty_drafts: i64,
    pub archived_drafts: i64,
    pub undated_drafts: i64,
    pub undated_draft: Option<Uuid>,
    pub own_channels: i64,
    pub channels: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct MoveNumbers {
    pub people: i64,
    pub brands: i64,
    pub credits: i64,
    pub plans: i64,
    pub drafts: i64,
    pub files: i64,
    pub planned_posts: i64,
    pub planned_places: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitReason {
    OwnChannel,
    MissingPlace,
    SecondStep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveResult {
    Moved,
    Opened,
    EmailInUse,
}

impl OldCredits {
    pub fn is_old_trial(&self, now: DateTime<Utc>) -> bool {
        self.plan == PlanKind::Trial && self.ends_at <= now
    }
}

impl OldWorkspace {
    pub fn list_open_people(&self) -> Vec<&OldPerson> {
        let people = self.people.iter();
        people.filter(|person| !person.is_closed).collect()
    }

    pub fn is_closed(&self) -> bool {
        self.list_open_people().is_empty() && self.subscription.is_none()
    }

    pub fn list_wait_reasons(&self) -> Vec<WaitReason> {
        let has_second_step = |person: &&OldPerson| person.has_second_step;
        let rules = [
            (self.waiting.own_channels > 0, WaitReason::OwnChannel),
            (
                self.drafts.iter().any(OldDraft::has_missing_place),
                WaitReason::MissingPlace,
            ),
            (
                self.list_open_people().iter().any(has_second_step),
                WaitReason::SecondStep,
            ),
        ];
        let found = rules.into_iter().filter(|(is_found, _)| *is_found);
        found.map(|(_, reason)| reason).collect()
    }

    pub fn list_files(&self) -> Vec<&str> {
        let files = self.drafts.iter().flat_map(|draft| &draft.files);
        let logo = self.brand.iter().filter_map(|brand| brand.logo.as_ref());
        files.chain(logo).map(String::as_str).collect()
    }

    pub fn list_all_files(&self) -> Vec<&str> {
        let archive = self.archive.iter().flat_map(|draft| &draft.files);
        let archive = archive.map(String::as_str);
        self.list_files().into_iter().chain(archive).collect()
    }

    pub fn count_numbers(&self) -> MoveNumbers {
        let turns = self.drafts.iter().map(|draft| draft.list_turns().len());
        let places = self.drafts.iter().map(|draft| draft.list_planned().len());
        MoveNumbers {
            people: self.list_open_people().len() as i64,
            brands: i64::from(self.brand.is_some()),
            credits: self.credits.as_ref().map_or(0, |credits| credits.left),
            plans: i64::from(self.subscription.is_some()),
            drafts: self.drafts.len() as i64,
            files: self.list_files().len() as i64,
            planned_posts: turns.sum::<usize>() as i64,
            planned_places: places.sum::<usize>() as i64,
        }
    }
}
