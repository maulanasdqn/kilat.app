use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::account::MemberRole;
use crate::domain::port::Result;
use crate::domain::team::TeamRepository;
use crate::domain::yes_guest::{
    GuestDraft, GuestEnd, GuestRepository, LinkReader, YesGuest, YesLink, YesLinkDraft,
};

#[derive(Default)]
pub(super) struct GuestShelf {
    guests: Vec<(Uuid, YesGuest)>,
    links: Vec<YesLinkDraft>,
}

#[async_trait]
impl GuestRepository for MemoryAccountRepository {
    async fn list_guests(&self, workspace_id: Uuid) -> Result<Vec<YesGuest>> {
        let rows = lock(&self.guests);
        let own = rows.guests.iter().filter(|(id, _)| *id == workspace_id);
        Ok(own.map(|(_, guest)| guest.clone()).collect())
    }

    async fn save_guest(&self, draft: &GuestDraft, max: i64) -> Result<GuestEnd> {
        let people = self.list_people(draft.workspace_id).await?;
        let invites = self.list_invites(draft.workspace_id).await?;
        let guests = self.list_guests(draft.workspace_id).await?;
        let people = people.into_iter().map(|person| person.email);
        let invites = invites.into_iter().map(|invite| invite.email);
        let count = guests.len();
        let guests = guests.into_iter().map(|guest| guest.email);
        let mut known = people.chain(invites).chain(guests);
        if known.any(|email| email == draft.email) {
            return Ok(GuestEnd::Known);
        }
        if i64::try_from(count).is_ok_and(|count| count >= max) {
            return Ok(GuestEnd::Full);
        }
        let guest = YesGuest {
            id: draft.id,
            email: draft.email.clone(),
            is_stopped: false,
        };
        let mut rows = lock(&self.guests);
        rows.guests.push((draft.workspace_id, guest));
        Ok(GuestEnd::Saved)
    }

    async fn delete_guest(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        let mut rows = lock(&self.guests);
        let is_other = |row: &(Uuid, YesGuest)| row.0 != workspace_id || row.1.id != id;
        rows.guests.retain(is_other);
        Ok(())
    }

    async fn save_guest_stop(&self, id: Uuid, is_stopped: bool) -> Result<()> {
        let mut rows = lock(&self.guests);
        let mut own = rows.guests.iter_mut();
        if let Some((_, guest)) = own.find(|(_, guest)| guest.id == id) {
            guest.is_stopped = is_stopped;
        }
        Ok(())
    }

    async fn save_yes_link(&self, draft: &YesLinkDraft) -> Result<()> {
        lock(&self.guests).links.push(draft.clone());
        Ok(())
    }

    async fn find_yes_link(&self, token_hash: &str) -> Result<Option<YesLink>> {
        let found = {
            let rows = lock(&self.guests);
            let mut open = rows.links.iter().filter(|row| row.expires_at > Utc::now());
            open.find(|row| row.token_hash == token_hash).cloned()
        };
        let Some(draft) = found else {
            return Ok(None);
        };
        let (guest_id, is_open) = match draft.reader {
            LinkReader::Guest(id) => {
                let guests = self.list_guests(draft.workspace_id).await?;
                (Some(id), guests.iter().any(|guest| guest.id == id))
            }
            LinkReader::Owner(id) => {
                let people = self.list_people(draft.workspace_id).await?;
                let mut owners = people.iter().filter(|row| row.role == MemberRole::Owner);
                let is_open = owners.any(|row| row.id == id && row.email == draft.email);
                (None, is_open)
            }
        };
        Ok(is_open.then_some(YesLink {
            workspace_id: draft.workspace_id,
            email: draft.email,
            guest_id,
        }))
    }
}
