use serde::Deserialize;

use crate::api::account_types::EmailRequest;
use crate::api::account_types::LinkRequest;
use crate::api::account_types::NewPasswordRequest;
use crate::api::account_types::Person;
use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::yes_calls::YesRule;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamRole {
    Owner,
    #[default]
    #[serde(other)]
    Editor,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TeamPerson {
    pub id: String,
    pub email: String,
    pub role: TeamRole,
    pub is_you: bool,
    #[serde(default)]
    pub has_weekly: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TeamInvite {
    pub id: String,
    pub email: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Team {
    pub people: Vec<TeamPerson>,
    pub invites: Vec<TeamInvite>,
    pub max: i64,
    pub can_invite: bool,
    #[serde(default)]
    pub yes_rule: YesRule,
    #[serde(default)]
    pub guests: Vec<YesGuest>,
    #[serde(default)]
    pub can_add_guest: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct YesGuest {
    pub id: String,
    pub email: String,
    pub is_stopped: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Invite {
    pub email: String,
    pub sender_email: String,
    pub brand_name: Option<String>,
    pub has_account: bool,
}

impl Team {
    pub fn is_full(&self) -> bool {
        let count = self.people.len() + self.invites.len();
        i64::try_from(count).is_ok_and(|count| count >= self.max)
    }

    pub fn can_add_person(&self) -> bool {
        self.can_invite && !self.is_full()
    }

    pub fn has_editor(&self) -> bool {
        self.people.len() > 1 || !self.invites.is_empty()
    }

    pub fn list_guest_mails(&self) -> Vec<String> {
        let guests = self.guests.iter().filter(|guest| !guest.is_stopped);
        guests.map(|guest| guest.email.clone()).collect()
    }

    pub fn is_owner(&self) -> bool {
        let mut people = self.people.iter();
        people.any(|person| person.is_you && person.role == TeamRole::Owner)
    }
}

pub async fn load_team() -> Result<Team, ApiError> {
    fetch_json("/account/team").await
}

pub async fn send_invite(email: String) -> Result<(), ApiError> {
    send_quiet("/account/team/invites", &EmailRequest { email }).await
}

pub async fn send_guest(email: String) -> Result<(), ApiError> {
    send_quiet("/account/team/guests", &EmailRequest { email }).await
}

pub async fn delete_guest(id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("/account/team/guests/{id}")).await
}

pub async fn delete_invite(id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("/account/team/invites/{id}")).await
}

pub async fn remove_person(id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("/account/team/people/{id}")).await
}

pub async fn load_invite(token: String) -> Result<Invite, ApiError> {
    send_json("/account/invite", &LinkRequest { token }).await
}

pub async fn accept_invite(token: String) -> Result<Person, ApiError> {
    send_json("/account/invite/accepted", &LinkRequest { token }).await
}

pub async fn create_member(token: String, password: String) -> Result<Person, ApiError> {
    let body = NewPasswordRequest { token, password };
    send_json("/account/invite/account", &body).await
}
