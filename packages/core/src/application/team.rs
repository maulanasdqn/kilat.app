use chrono::{Duration, Utc};
use uuid::Uuid;

use super::account_service::{map_used_email, AccountService, OpenSession};
use super::team_mail::{build_end_mail, build_invite_mail, build_join_mail};
use crate::domain::account::{
    build_email_key, validate_password, AccountDraft, MemberRole, Person,
};
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::team::{InviteDraft, InviteEnd, OpenInvite, TeamInvite, TeamPerson};
use crate::domain::validation::validate_email;
use crate::infrastructure::secret_token::{build_secret_token, build_token_hash};

const INVITE_DAYS: i64 = 7;
const OLD_INVITE: &str = "This invite is old or was used before. Ask for a new one.";
const OTHER_INVITE: &str = "This invite is for a different email. Log in with that email first.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamDoor {
    pub workspace_id: Uuid,
    pub is_new: bool,
}

pub struct WantedPerson<'a> {
    pub email: &'a str,
    pub brand_name: &'a str,
    pub max: i64,
}

fn build_missing() -> DomainError {
    DomainError::NotFound("This person is not in your team.".to_string())
}

impl AccountService {
    pub async fn send_invite(
        &self,
        (sender, workspace_id): (&Person, Uuid),
        wanted: WantedPerson<'_>,
    ) -> Result<()> {
        let email = build_email_key(wanted.email);
        validate_email(&email)?;
        let token = build_secret_token();
        let draft = InviteDraft {
            id: Uuid::new_v4(),
            workspace_id,
            sender_id: sender.id,
            token_hash: build_token_hash(&token),
            expires_at: Utc::now() + Duration::days(INVITE_DAYS),
            email,
        };
        match self.ports.accounts.save_invite(&draft, wanted.max).await? {
            InviteEnd::Saved => {}
            InviteEnd::Known => {
                let text = format!("{} is in your team now.", draft.email);
                return Err(DomainError::InvalidInput(text));
            }
            InviteEnd::Full => {
                let text = format!("Your plan has {} people.", wanted.max);
                return Err(DomainError::QuotaExceeded(text));
            }
        }
        let link = self.build_page_link(&format!("/join?token={token}"));
        let mail = build_invite_mail(&draft.email, (&sender.email, wanted.brand_name), &link);
        let sent = self.send_mail(&mail).await;
        if sent.is_err() {
            let accounts = &self.ports.accounts;
            accounts.delete_invite(workspace_id, draft.id).await?;
        }
        sent
    }

    pub async fn find_invite(&self, token: &str) -> Result<OpenInvite> {
        let hash = build_token_hash(token);
        let found = self.ports.accounts.find_invite(&hash).await?;
        found.ok_or_else(|| DomainError::InvalidInput(OLD_INVITE.to_string()))
    }

    pub async fn join_team(&self, person: &Person, token: &str) -> Result<TeamDoor> {
        let hash = build_token_hash(token);
        let accounts = &self.ports.accounts;
        if let Some(workspace_id) = accounts.find_used_invite(&hash, person.id).await? {
            return Ok(TeamDoor {
                workspace_id,
                is_new: false,
            });
        }
        let invite = self.find_invite(token).await?;
        if invite.email != person.email {
            return Err(DomainError::InvalidInput(OTHER_INVITE.to_string()));
        }
        let joined = accounts.use_invite(&hash, person.id).await?;
        let joined = joined.map(|workspace_id| TeamDoor {
            workspace_id,
            is_new: true,
        });
        joined.ok_or_else(|| DomainError::InvalidInput(OLD_INVITE.to_string()))
    }

    pub async fn send_join_news(
        &self,
        (workspace_id, brand_name): (Uuid, &str),
        email: &str,
    ) -> Result<()> {
        let people = self.list_team(workspace_id).await?;
        let owner = people.iter().find(|row| row.role == MemberRole::Owner);
        let Some(owner) = owner else {
            return Ok(());
        };
        let owner = self.ports.accounts.find_person(&owner.email).await?;
        let Some(owner) = owner.filter(Person::is_confirmed) else {
            return Ok(());
        };
        let link = self.build_page_link("/settings/team");
        let mail = build_join_mail(&owner.email, (email, brand_name), &link);
        self.send_mail(&mail).await
    }

    pub async fn create_member(&self, token: &str, password: &str) -> Result<OpenSession> {
        validate_password(password)?;
        let invite = self.find_invite(token).await?;
        let draft = AccountDraft {
            email: invite.email,
            password_hash: self.vault.build_password_hash(password).await?,
        };
        let accounts = &self.ports.accounts;
        let created = accounts
            .create_member(&build_token_hash(token), &draft)
            .await;
        let person = created.map_err(map_used_email)?;
        let person = person.ok_or_else(|| DomainError::InvalidInput(OLD_INVITE.to_string()))?;
        self.create_session(person).await
    }

    pub async fn remove_person(
        &self,
        (workspace_id, brand_name): (Uuid, &str),
        person: &TeamPerson,
    ) -> Result<()> {
        let accounts = &self.ports.accounts;
        if !accounts.remove_person(workspace_id, person.id).await? {
            return Err(build_missing());
        }
        let mail = build_end_mail(&person.email, brand_name);
        if let Err(error) = self.send_mail(&mail).await {
            tracing::warn!(%error, "Did not tell a person about the end in a team.");
        }
        Ok(())
    }

    pub async fn list_team(&self, workspace_id: Uuid) -> Result<Vec<TeamPerson>> {
        self.ports.accounts.list_people(workspace_id).await
    }

    pub async fn list_invites(&self, workspace_id: Uuid) -> Result<Vec<TeamInvite>> {
        self.ports.accounts.list_invites(workspace_id).await
    }

    pub async fn delete_invite(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        self.ports.accounts.delete_invite(workspace_id, id).await
    }

    pub async fn find_staff_person(&self, email: &str) -> Result<Option<Person>> {
        self.ports.accounts.find_person(email).await
    }

    pub async fn has_account(&self, email: &str) -> Result<bool> {
        Ok(self.ports.accounts.find_person(email).await?.is_some())
    }

    pub async fn find_team_person(&self, workspace_id: Uuid, id: Uuid) -> Result<TeamPerson> {
        let people = self.ports.accounts.list_people(workspace_id).await?;
        let found = people.into_iter().find(|person| person.id == id);
        found.ok_or_else(build_missing)
    }
}
