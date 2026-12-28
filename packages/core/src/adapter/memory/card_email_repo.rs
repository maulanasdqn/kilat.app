use async_trait::async_trait;
use chrono::{Duration, Utc};
use uuid::Uuid;

use super::{lock, MemoryFolderRepository};
use crate::domain::card_email::{
    build_address_key, AddressBook, CardEmail, CardEmailRepository, EmailStart, EmailState,
    MOST_EMAILS, MOST_FIRST_EMAILS,
};
use crate::domain::next_email::ClosedAddress;
use crate::domain::port::Result;
use crate::domain::project_card::ProjectCard;

fn is_same(row: &CardEmail, email: &CardEmail) -> bool {
    row.card_id == email.card_id && row.turn == email.turn && row.is_for(&email.address)
}

fn is_new_first(row: &CardEmail) -> bool {
    let is_written = matches!(row.state, EmailState::Writing | EmailState::Ready);
    row.turn == 1 && is_written && row.started_at > Utc::now() - Duration::days(1)
}

#[async_trait]
impl CardEmailRepository for MemoryFolderRepository {
    async fn find_email(&self, (card_id, address): (Uuid, &str)) -> Result<Option<CardEmail>> {
        let emails = lock(&self.emails);
        let rows = emails.iter().map(|(_, email)| email);
        let rows = rows.filter(|email| email.card_id == card_id && email.is_for(address));
        Ok(rows.max_by_key(|email| email.turn).cloned())
    }

    async fn start_email(&self, workspace_id: Uuid, email: &CardEmail) -> Result<EmailStart> {
        let book = self.load_address(workspace_id, &email.address).await?;
        let mut emails = lock(&self.emails);
        let old = emails.iter().find(|(_, row)| is_same(row, email));
        let old = old.map(|(_, row)| row.clone().build_shown(Utc::now()));
        let is_sent = old.as_ref().is_some_and(|old| old.sent_at.is_some());
        if is_sent || book.has_no || book.sent_count >= MOST_EMAILS {
            return Ok(EmailStart::Closed);
        }
        if old.is_some_and(|old| old.state == EmailState::Writing) {
            return Ok(EmailStart::Running);
        }
        let others = emails.iter().filter(|(owner, row)| {
            *owner == workspace_id && !is_same(row, email) && is_new_first(row)
        });
        let count = i64::try_from(others.count()).unwrap_or(i64::MAX);
        if email.turn == 1 && count >= MOST_FIRST_EMAILS {
            return Ok(EmailStart::Full);
        }
        emails.retain(|(_, row)| !is_same(row, email));
        emails.push((workspace_id, email.clone()));
        Ok(EmailStart::Started)
    }

    async fn save_email(&self, email: &CardEmail) -> Result<()> {
        let mut emails = lock(&self.emails);
        let mut rows = emails.iter_mut().map(|(_, row)| row);
        if let Some(row) = rows.find(|row| is_same(row, email) && row.sent_at.is_none()) {
            *row = email.clone();
        }
        Ok(())
    }

    async fn save_sent(&self, email: &CardEmail) -> Result<bool> {
        let mut emails = lock(&self.emails);
        let mut rows = emails.iter_mut().map(|(_, row)| row);
        let row = rows.find(|row| is_same(row, email) && row.is_open());
        let is_new = row.is_some();
        if let Some(row) = row {
            row.sent_at = Some(Utc::now());
        }
        Ok(is_new)
    }

    async fn list_emails(
        &self,
        (project_ids, card_ids): (&[Uuid], &[Uuid]),
    ) -> Result<Vec<CardEmail>> {
        let emails = lock(&self.emails);
        let rows = emails.iter().map(|(_, email)| email).filter(|email| {
            let is_open = email.sent_at.is_none() || card_ids.contains(&email.card_id);
            is_open && project_ids.contains(&email.project_id)
        });
        Ok(rows.cloned().collect())
    }

    async fn list_closed(&self, workspace_id: Uuid) -> Result<Vec<ClosedAddress>> {
        let closed = lock(&self.closed);
        let own = closed.iter().filter(|(owner, _)| *owner == workspace_id);
        Ok(own.rev().map(|(_, row)| row.clone()).collect())
    }

    async fn load_address(&self, workspace_id: Uuid, address: &str) -> Result<AddressBook> {
        let key = build_address_key(address);
        let closed = self.list_closed(workspace_id).await?;
        let is_closed = closed.iter().any(|row| row.address == key);
        let emails = lock(&self.emails);
        let sent = emails.iter().filter(|(owner, row)| {
            let is_own = *owner == workspace_id && row.sent_at.is_some();
            is_own && build_address_key(&row.address) == key
        });
        Ok(AddressBook {
            sent_count: i64::try_from(sent.count()).unwrap_or(i64::MAX),
            has_no: is_closed,
        })
    }

    async fn save_no(&self, workspace_id: Uuid, card: &ProjectCard) -> Result<()> {
        let key = build_address_key(&card.fields.email);
        lock(&self.emails).retain(|(owner, row)| {
            let is_lost = *owner == workspace_id && build_address_key(&row.address) == key;
            !is_lost || row.sent_at.is_some()
        });
        let row = ClosedAddress {
            address: key,
            company: card.fields.title.clone(),
            project_id: card.project_id,
        };
        lock(&self.closed).push((workspace_id, row));
        Ok(())
    }

    async fn find_postal_address(&self, workspace_id: Uuid) -> Result<Option<String>> {
        Ok(lock(&self.postal).get(&workspace_id).cloned())
    }

    async fn save_postal_address(&self, workspace_id: Uuid, address: &str) -> Result<()> {
        lock(&self.postal).insert(workspace_id, address.to_string());
        Ok(())
    }
}
