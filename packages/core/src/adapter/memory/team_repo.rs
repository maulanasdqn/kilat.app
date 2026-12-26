use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::account_repo::build_tenant;
use super::{lock, MemoryAccountRepository};
use crate::domain::account::{AccountDraft, MemberRole, Person, SignedIn};
use crate::domain::account_port::AccountRepository;
use crate::domain::own_brand::OwnBrandRepository;
use crate::domain::port::Result;
use crate::domain::team::{
    list_each_once, InviteDraft, InviteEnd, OpenInvite, TeamInvite, TeamPerson, TeamRepository,
};
use crate::domain::yes_guest::GuestRepository;

impl MemoryAccountRepository {
    fn list_rows(&self) -> Vec<SignedIn> {
        let accounts = lock(&self.accounts);
        let brands = lock(&self.brands);
        accounts.iter().chain(brands.iter()).cloned().collect()
    }

    fn find_open_invite(&self, token_hash: &str) -> Option<InviteDraft> {
        let invites = lock(&self.invites);
        let mut open = invites.iter().filter(|row| row.expires_at > Utc::now());
        open.find(|row| row.token_hash == token_hash).cloned()
    }
}

#[async_trait]
impl TeamRepository for MemoryAccountRepository {
    async fn list_people(&self, workspace_id: Uuid) -> Result<Vec<TeamPerson>> {
        let brands = self.list_account_brands(workspace_id).await?;
        let rows = self.list_rows().into_iter();
        let rows = rows.filter(|row| brands.contains(&row.tenant.id));
        let people = rows.map(|row| TeamPerson {
            id: row.person.id,
            email: row.person.email,
            role: row.role,
        });
        Ok(list_each_once(people.collect()))
    }

    async fn list_invites(&self, workspace_id: Uuid) -> Result<Vec<TeamInvite>> {
        let brands = self.list_account_brands(workspace_id).await?;
        let invites = lock(&self.invites);
        let own = invites
            .iter()
            .filter(|row| brands.contains(&row.workspace_id) && row.expires_at > Utc::now());
        let own = own.map(|row| TeamInvite {
            id: row.id,
            email: row.email.clone(),
        });
        Ok(own.collect())
    }

    async fn save_invite(&self, draft: &InviteDraft, max: i64) -> Result<InviteEnd> {
        let people = self.list_people(draft.workspace_id).await?;
        let guests = self.list_guests(draft.workspace_id).await?;
        let is_guest = guests.iter().any(|guest| guest.email == draft.email);
        if is_guest || people.iter().any(|person| person.email == draft.email) {
            return Ok(InviteEnd::Known);
        }
        let mut invites = self.list_invites(draft.workspace_id).await?;
        invites.retain(|invite| invite.email != draft.email);
        let count = people.len() + invites.len();
        if i64::try_from(count).is_ok_and(|count| count >= max) {
            return Ok(InviteEnd::Full);
        }
        let mut rows = lock(&self.invites);
        rows.retain(|row| (row.workspace_id, &row.email) != (draft.workspace_id, &draft.email));
        rows.push(draft.clone());
        Ok(InviteEnd::Saved)
    }

    async fn delete_invite(&self, _workspace_id: Uuid, id: Uuid) -> Result<()> {
        lock(&self.invites).retain(|row| row.id != id);
        Ok(())
    }

    async fn find_invite(&self, token_hash: &str) -> Result<Option<OpenInvite>> {
        let Some(invite) = self.find_open_invite(token_hash) else {
            return Ok(None);
        };
        let rows = self.list_rows();
        let sender = rows.iter().find(|row| row.person.id == invite.sender_id);
        Ok(sender.map(|sender| OpenInvite {
            workspace_id: invite.workspace_id,
            email: invite.email,
            sender_email: sender.person.email.clone(),
        }))
    }

    async fn use_invite(&self, token_hash: &str, person_id: Uuid) -> Result<Option<Uuid>> {
        let rows = self.list_rows();
        let person = rows.iter().find(|row| row.person.id == person_id);
        let invite = self.find_open_invite(token_hash);
        let (Some(person), Some(invite)) = (person, invite) else {
            return Ok(None);
        };
        if invite.email != person.person.email {
            return Ok(None);
        }
        self.save_confirmation(person_id).await?;
        for id in self.list_account_brands(invite.workspace_id).await? {
            if let Some(row) = rows.iter().find(|row| row.tenant.id == id) {
                lock(&self.brands).push(SignedIn {
                    person: person.person.clone(),
                    tenant: row.tenant.clone(),
                    role: MemberRole::Editor,
                });
            }
        }
        lock(&self.invites).retain(|row| row.id != invite.id);
        let workspace_id = invite.workspace_id;
        lock(&self.used_invites).push((invite, person_id));
        Ok(Some(workspace_id))
    }

    async fn find_used_invite(&self, token_hash: &str, person_id: Uuid) -> Result<Option<Uuid>> {
        let id = {
            let used = lock(&self.used_invites);
            let mut rows = used.iter().filter(|(_, id)| *id == person_id);
            let found = rows.find(|(invite, _)| invite.token_hash == token_hash);
            found.map(|(invite, _)| invite.workspace_id)
        };
        let own = self.list_own_brands(person_id).await?;
        Ok(id.filter(|id| own.contains(id)))
    }

    async fn create_member(
        &self,
        token_hash: &str,
        draft: &AccountDraft,
    ) -> Result<Option<Person>> {
        let Some(invite) = self.find_open_invite(token_hash) else {
            return Ok(None);
        };
        let draft = AccountDraft {
            email: invite.email,
            password_hash: draft.password_hash.clone(),
        };
        let person = self.create_account(&draft).await?;
        self.use_invite(token_hash, person.id).await?;
        let mut brands = lock(&self.brands);
        let first = brands.iter().position(|row| row.person.id == person.id);
        let first = first.map(|place| brands.remove(place));
        let mut accounts = lock(&self.accounts);
        let own = accounts.iter_mut().find(|row| row.person.id == person.id);
        if let (Some(first), Some(own)) = (first, own) {
            own.tenant = first.tenant;
            own.role = first.role;
        }
        Ok(Some(person))
    }

    async fn remove_person(&self, workspace_id: Uuid, person_id: Uuid) -> Result<bool> {
        let brands = self.list_account_brands(workspace_id).await?;
        let is_joined = |row: &SignedIn| {
            row.person.id == person_id
                && brands.contains(&row.tenant.id)
                && row.role == MemberRole::Editor
        };
        if !self.list_rows().iter().any(is_joined) {
            return Ok(false);
        }
        lock(&self.brands).retain(|row| !is_joined(row));
        let mut accounts = lock(&self.accounts);
        if let Some(own) = accounts.iter_mut().find(|row| is_joined(row)) {
            own.tenant = build_tenant(&own.person.email);
            own.role = MemberRole::Owner;
        }
        Ok(true)
    }
}
