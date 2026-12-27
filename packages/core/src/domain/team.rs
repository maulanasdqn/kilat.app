use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::account::{AccountDraft, MemberRole, Person};
use super::port::Result;
use super::post::Post;

pub const TRIAL_PEOPLE: i64 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamPerson {
    pub id: Uuid,
    pub email: String,
    pub role: MemberRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TeamInvite {
    pub id: Uuid,
    pub email: String,
}

#[derive(Debug, Clone)]
pub struct InviteDraft {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub sender_id: Uuid,
    pub email: String,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OpenInvite {
    pub workspace_id: Uuid,
    pub email: String,
    pub sender_email: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InviteEnd {
    Saved,
    Known,
    Full,
}

pub fn list_each_once(rows: Vec<TeamPerson>) -> Vec<TeamPerson> {
    let mut people: Vec<TeamPerson> = Vec::new();
    for row in rows {
        match people.iter_mut().find(|person| person.id == row.id) {
            Some(known) if row.role == MemberRole::Owner => known.role = row.role,
            Some(_) => {}
            None => people.push(row),
        }
    }
    people.sort_by_key(|person| person.role != MemberRole::Owner);
    people
}

pub fn find_owner(people: &[TeamPerson]) -> Option<&TeamPerson> {
    let mut people = people.iter();
    people.find(|person| person.role == MemberRole::Owner)
}

impl Post {
    pub fn find_maker<'a>(&self, people: &'a [TeamPerson]) -> Option<&'a TeamPerson> {
        let find = |id: Uuid| people.iter().find(|person| person.id == id);
        let planner = self.plan.as_ref()?.planned_by;
        let maker = self.find_maker_id().and_then(find);
        maker.or_else(|| planner.and_then(find))
    }

    pub fn find_answer_person<'a>(&self, people: &'a [TeamPerson]) -> Option<&'a TeamPerson> {
        self.find_maker(people).or_else(|| find_owner(people))
    }

    pub fn has_lost_maker(&self, people: &[TeamPerson]) -> bool {
        self.find_maker_id().is_some() && self.find_maker(people).is_none()
    }
}

#[async_trait]
pub trait TeamRepository: Send + Sync {
    async fn list_people(&self, workspace_id: Uuid) -> Result<Vec<TeamPerson>>;
    async fn list_invites(&self, workspace_id: Uuid) -> Result<Vec<TeamInvite>>;
    async fn save_invite(&self, draft: &InviteDraft, max: i64) -> Result<InviteEnd>;
    async fn delete_invite(&self, workspace_id: Uuid, id: Uuid) -> Result<()>;
    async fn find_invite(&self, token_hash: &str) -> Result<Option<OpenInvite>>;
    async fn use_invite(&self, token_hash: &str, person_id: Uuid) -> Result<Option<Uuid>>;
    async fn find_used_invite(&self, token_hash: &str, person_id: Uuid) -> Result<Option<Uuid>>;
    async fn create_member(&self, token_hash: &str, draft: &AccountDraft)
        -> Result<Option<Person>>;
    async fn remove_person(&self, workspace_id: Uuid, person_id: Uuid) -> Result<bool>;
}

#[cfg(test)]
#[path = "team_tests.rs"]
mod tests;
