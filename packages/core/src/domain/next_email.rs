use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::card_email::{build_address_key, CardEmail, EmailState, LastEmail, MOST_EMAILS};
use super::email_words::EmailWords;
use super::project::{Project, ProjectStatus, StatusType};
use super::project_card::ProjectCard;

const RUN_MINUTES: i64 = 3;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ClosedAddress {
    pub address: String,
    pub company: String,
    pub project_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingEmail {
    pub card: ProjectCard,
    pub turn: i64,
    pub subject: Option<String>,
    pub last_sent_at: Option<DateTime<Utc>>,
}

impl Project {
    pub fn find_emailed_status(&self) -> Option<&ProjectStatus> {
        let is_emailed =
            |status: &&ProjectStatus| status.is_fixed && status.status_type == StatusType::Active;
        self.statuses.iter().find(is_emailed)
    }

    fn is_waiting(&self, card: &ProjectCard) -> bool {
        let status = self.find_status(card.status_id);
        status.is_some_and(|status| status.status_type == StatusType::Waiting)
    }

    fn is_emailed(&self, card: &ProjectCard) -> bool {
        let status = self.find_emailed_status();
        status.is_some_and(|status| status.id == card.status_id)
    }
}

#[must_use]
pub fn find_next_turn(
    (project, card): (&Project, &ProjectCard),
    email: Option<&CardEmail>,
    today: NaiveDate,
) -> Option<i64> {
    let Some(email) = email else {
        return project.is_waiting(card).then_some(1);
    };
    let is_due = card.fields.day.is_some_and(|day| day <= today);
    let can_follow = project.is_emailed(card);
    match (email.sent_at.is_some(), email.turn) {
        (false, 1) => project.is_waiting(card).then_some(1),
        (false, turn) => can_follow.then_some(turn),
        (true, turn) => (can_follow && is_due && turn < MOST_EMAILS).then_some(turn + 1),
    }
}

impl CardEmail {
    #[must_use]
    pub fn build_next(self, writer_id: Option<Uuid>) -> Self {
        let last = self.sent_at.map(|sent_at| LastEmail {
            words: self.words.clone(),
            sent_at,
        });
        Self {
            writer_id,
            turn: self.turn + 1,
            state: EmailState::Writing,
            words: EmailWords::default(),
            is_own: false,
            own_words: None,
            reasons: Vec::new(),
            last,
            writes: 0,
            problem: None,
            started_at: Utc::now(),
            sent_at: None,
            ..self
        }
    }

    pub fn is_running(&self, now: DateTime<Utc>) -> bool {
        self.state == EmailState::Writing && now - self.started_at <= Duration::minutes(RUN_MINUTES)
    }
}

impl WaitingEmail {
    #[must_use]
    pub fn build(
        (project, card): (&Project, &ProjectCard),
        emails: &[CardEmail],
        today: NaiveDate,
    ) -> Option<Self> {
        let own = emails
            .iter()
            .filter(|email| email.card_id == card.id && email.is_for(&card.fields.email));
        let email = own.max_by_key(|email| email.turn)?;
        if email.is_running(Utc::now()) {
            return None;
        }
        let turn = find_next_turn((project, card), Some(email), today)?;
        let last = email.last.as_ref().map(|last| last.sent_at);
        Some(Self {
            card: card.clone(),
            turn,
            subject: email.is_open().then(|| email.words.subject.clone()),
            last_sent_at: email.sent_at.or(last),
        })
    }
}

impl ClosedAddress {
    pub fn is_for(&self, card: &ProjectCard) -> bool {
        self.address == build_address_key(&card.fields.email)
    }
}

#[cfg(test)]
#[path = "next_email_tests.rs"]
mod tests;
