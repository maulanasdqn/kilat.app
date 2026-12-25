use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::account::{MemberRole, Person, SignedIn};
use crate::domain::mail_choice::{
    DailyReader, DailyTurn, MailChoiceRepository, MailKind, WeekTurn,
};
use crate::domain::port::Result;

impl MemoryAccountRepository {
    fn list_workspaces(&self, main: &SignedIn) -> Vec<Uuid> {
        let removed = lock(&self.removed);
        let mut own = self.list_all(main);
        own.retain(|id| !removed.contains_key(id));
        own
    }

    fn list_all(&self, main: &SignedIn) -> Vec<Uuid> {
        let brands = lock(&self.brands);
        let own = brands.iter().filter(|row| row.person.id == main.person.id);
        let others = own.map(|row| row.tenant.id);
        std::iter::once(main.tenant.id).chain(others).collect()
    }

    fn find_by(&self, is_match: impl Fn(&Person) -> bool) -> Option<Person> {
        let rows = lock(&self.accounts);
        let found = rows.iter().find(|row| is_match(&row.person));
        found.map(|row| row.person.clone())
    }
}

#[async_trait]
impl MailChoiceRepository for MemoryAccountRepository {
    async fn find_mail_person(&self, person_id: Uuid) -> Result<Option<Person>> {
        Ok(self.find_by(|person| person.id == person_id))
    }

    async fn list_owners(&self, workspace_id: Uuid) -> Result<Vec<Person>> {
        let rows = lock(&self.accounts);
        let own = rows.iter().filter(|row| {
            let is_owner = row.role == MemberRole::Owner;
            row.tenant.id == workspace_id && is_owner && row.person.left_at.is_none()
        });
        Ok(own.map(|row| row.person.clone()).collect())
    }

    async fn find_key_person(&self, key: &str) -> Result<Option<Person>> {
        Ok(self.find_by(|person| person.mails.key.as_deref() == Some(key)))
    }

    async fn save_mail_key(&self, person_id: Uuid, key: &str) -> Result<String> {
        let mut saved = key.to_string();
        self.save_person(person_id, |person| {
            saved.clone_from(person.mails.key.get_or_insert_with(|| key.to_string()));
        })?;
        Ok(saved)
    }

    async fn save_mail_choice(
        &self,
        person_id: Uuid,
        (kind, is_on): (MailKind, bool),
    ) -> Result<()> {
        self.save_person(person_id, |person| {
            person.mails.stopped.retain(|stopped| *stopped != kind);
            if !is_on {
                person.mails.stopped.push(kind);
            }
        })
    }

    async fn list_daily_readers(&self, since: DateTime<Utc>) -> Result<Vec<DailyReader>> {
        let rows = lock(&self.accounts);
        let open = rows.iter().filter(|row| {
            let person = &row.person;
            person.can_get_mail(MailKind::Daily) && person.mails.is_daily_open(since)
        });
        let readers = open.map(|row| DailyReader {
            person: row.person.clone(),
            workspace_ids: self.list_workspaces(row),
        });
        Ok(readers.collect())
    }

    async fn take_daily_turn(&self, person_id: Uuid, turn: DailyTurn) -> Result<bool> {
        let mut is_open = false;
        self.save_person(person_id, |person| {
            is_open = person.mails.is_daily_open(turn.since);
            if is_open {
                person.mails.daily_at = Some(turn.now);
            }
        })?;
        Ok(is_open)
    }

    async fn save_daily_posts(&self, person_id: Uuid, posts: &[String]) -> Result<()> {
        self.save_person(person_id, |person| {
            person.mails.daily_posts = posts.to_vec();
        })
    }

    async fn save_post_mail(&self, person_id: Uuid, mailed_at: DateTime<Utc>) -> Result<()> {
        self.save_person(person_id, |person| person.mails.mailed_at = Some(mailed_at))
    }

    async fn save_late_posts(&self, person_id: Uuid, posts: &[String]) -> Result<()> {
        self.save_person(person_id, |person| {
            person.mails.late_posts = posts.to_vec();
        })
    }

    async fn list_weekly_readers(&self) -> Result<Vec<DailyReader>> {
        let rows = lock(&self.accounts);
        let open = rows.iter();
        let open = open.filter(|row| row.person.can_get_mail(MailKind::Weekly));
        let readers = open.map(|row| DailyReader {
            person: row.person.clone(),
            workspace_ids: self.list_workspaces(row),
        });
        Ok(readers.collect())
    }

    async fn take_week_turn(&self, turn: WeekTurn) -> Result<Option<Vec<String>>> {
        let mut weeks = lock(&self.weeks);
        let key = (turn.person_id, turn.workspace_id);
        let old = weeks.get(&key).cloned();
        if old
            .as_ref()
            .is_some_and(|(week, _)| *week == Some(turn.monday))
        {
            return Ok(None);
        }
        let keys = old.map(|(_, keys)| keys).unwrap_or_default();
        weeks.insert(key, (Some(turn.monday), keys.clone()));
        Ok(Some(keys))
    }

    async fn restore_week_turn(&self, turn: WeekTurn) -> Result<()> {
        let key = (turn.person_id, turn.workspace_id);
        if let Some((week, _)) = lock(&self.weeks).get_mut(&key) {
            *week = None;
        }
        Ok(())
    }

    async fn save_week_keys(&self, turn: WeekTurn, keys: &[String]) -> Result<()> {
        let key = (turn.person_id, turn.workspace_id);
        lock(&self.weeks).insert(key, (Some(turn.monday), keys.to_vec()));
        Ok(())
    }
}
