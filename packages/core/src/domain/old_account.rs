use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::billing::Subscription;
use super::credit::PlanKind;

#[derive(Debug, Clone, Deserialize)]
pub struct OldPerson {
    pub id: String,
    pub email: String,
    pub password_hash: Option<String>,
    pub is_confirmed: bool,
    pub is_closed: bool,
    pub has_second_step: bool,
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
}

#[derive(Debug, Clone, Deserialize)]
pub struct OldCredits {
    pub id: Uuid,
    pub plan: PlanKind,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub left: i64,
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
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WaitingWork {
    pub drafts: i64,
    pub planned_posts: i64,
    pub channels: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MoveNumbers {
    pub people: i64,
    pub brands: i64,
    pub credits: i64,
    pub plans: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveResult {
    Moved,
    Opened,
    EmailInUse,
}

impl OldWorkspace {
    pub fn list_open_people(&self) -> Vec<&OldPerson> {
        let people = self.people.iter();
        people.filter(|person| !person.is_closed).collect()
    }

    pub fn count_numbers(&self) -> MoveNumbers {
        MoveNumbers {
            people: self.list_open_people().len() as i64,
            brands: i64::from(self.brand.is_some()),
            credits: self.credits.as_ref().map_or(0, |credits| credits.left),
            plans: i64::from(self.subscription.is_some()),
        }
    }
}
