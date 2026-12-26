use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::account::{
    AccountDraft, EmailLinkDraft, EmailLinkKind, MemberRole, Person, SessionDraft, SignedIn,
};
use crate::domain::account_port::AccountRepository;
use crate::domain::email_change::NewEmailDraft;
use crate::domain::entity::{Tenant, TenantPlan};
use crate::domain::error::DomainError;
use crate::domain::mail_choice::MailChoices;
use crate::domain::phone::{Phone, PhoneMessage};
use crate::domain::port::Result;
use crate::domain::second_step::SecondStep;
use crate::domain::team::InviteDraft;

use super::guest_repo::GuestShelf;
use super::launch_repo::LaunchRow;

const REQUESTS_PER_MINUTE: i32 = 10;
const PARALLEL_JOBS: i32 = 2;

type WeekRow = (Option<NaiveDate>, Vec<String>);

#[derive(Default)]
pub struct MemoryAccountRepository {
    pub(super) accounts: Mutex<Vec<SignedIn>>,
    pub(super) sessions: Mutex<Vec<SessionDraft>>,
    links: Mutex<Vec<EmailLinkDraft>>,
    pub(super) invites: Mutex<Vec<InviteDraft>>,
    pub(super) used_invites: Mutex<Vec<(InviteDraft, Uuid)>>,
    pub(super) guests: Mutex<GuestShelf>,
    pub(super) new_emails: Mutex<Vec<NewEmailDraft>>,
    pub(super) brands: Mutex<Vec<SignedIn>>,
    pub(super) open_brands: Mutex<HashMap<String, Uuid>>,
    pub(super) open_times: Mutex<HashMap<Uuid, DateTime<Utc>>>,
    pub(super) post_owners: Mutex<HashMap<Uuid, Uuid>>,
    pub(super) weeks: Mutex<HashMap<(Uuid, Uuid), WeekRow>>,
    pub(super) removed: Mutex<HashMap<Uuid, DateTime<Utc>>>,
    pub(super) waits: Mutex<HashMap<Uuid, DateTime<Utc>>>,
    pub(super) phones: Mutex<HashMap<String, Phone>>,
    pub(super) devices: Mutex<HashMap<String, (Uuid, Option<String>)>>,
    pub(super) steps: Mutex<HashMap<Uuid, SecondStep>>,
    pub(super) launches: Mutex<Vec<LaunchRow>>,
    pub(super) messages: Mutex<Vec<(String, PhoneMessage)>>,
}

pub(super) fn build_tenant(email: &str) -> Tenant {
    Tenant {
        id: Uuid::new_v4(),
        email: email.to_string(),
        api_key: format!("sk_{}", Uuid::new_v4()),
        plan: TenantPlan::Free,
        active: true,
        rate_limit_rpm: REQUESTS_PER_MINUTE,
        concurrent_limit: PARALLEL_JOBS,
        webhook_url: None,
        created_at: Utc::now(),
    }
}

impl MemoryAccountRepository {
    pub(super) fn save_person(&self, id: Uuid, change: impl FnOnce(&mut Person)) -> Result<()> {
        let mut rows = lock(&self.accounts);
        let found = rows.iter_mut().find(|row| row.person.id == id);
        let account = found.ok_or_else(|| DomainError::NotFound(format!("person {id}")))?;
        change(&mut account.person);
        Ok(())
    }

    pub(super) fn find_session_person(&self, token_hash: &str) -> Option<Uuid> {
        let sessions = lock(&self.sessions);
        let mut rows = sessions.iter();
        let open = rows.find(|row| row.token_hash == token_hash && row.expires_at > Utc::now());
        open.map(|session| session.person_id)
    }

    pub(super) fn delete_person_sessions(&self, person_id: Uuid) {
        lock(&self.sessions).retain(|row| row.person_id != person_id);
    }

    pub fn hide_person(&self, email: &str) {
        let mut rows = lock(&self.accounts);
        let mut found = rows.iter_mut().filter(|row| row.person.email == email);
        if let Some(row) = found.next() {
            row.person.is_unopened = true;
        }
    }

    pub fn join_workspace(&self, (email, owner): (&str, &str)) {
        let mut rows = lock(&self.accounts);
        let found = rows.iter().find(|row| row.person.email == owner);
        let tenant = found.map(|row| row.tenant.clone());
        let editor = rows.iter_mut().find(|row| row.person.email == email);
        if let (Some(tenant), Some(editor)) = (tenant, editor) {
            editor.tenant = tenant;
            editor.role = MemberRole::Editor;
        }
    }
}

#[async_trait]
impl AccountRepository for MemoryAccountRepository {
    async fn create_account(&self, draft: &AccountDraft) -> Result<Person> {
        let mut rows = lock(&self.accounts);
        if rows.iter().any(|row| row.person.email == draft.email) {
            return Err(DomainError::AlreadyExists(draft.email.clone()));
        }
        let person = Person {
            id: Uuid::new_v4(),
            email: draft.email.clone(),
            password_hash: draft.password_hash.clone(),
            confirmed_at: None,
            mails: MailChoices::default(),
            is_unopened: false,
            left_at: None,
            created_at: Utc::now(),
        };
        rows.push(SignedIn {
            person: person.clone(),
            tenant: build_tenant(&draft.email),
            role: MemberRole::Owner,
        });
        Ok(person)
    }

    async fn find_person(&self, email: &str) -> Result<Option<Person>> {
        let rows = lock(&self.accounts);
        let found = rows.iter().find(|row| row.person.email == email);
        Ok(found.map(|row| row.person.clone()))
    }

    async fn save_session(&self, draft: &SessionDraft) -> Result<()> {
        lock(&self.sessions).push(draft.clone());
        Ok(())
    }

    async fn find_session(&self, token_hash: &str) -> Result<Option<SignedIn>> {
        let person_id = self.find_session_person(token_hash);
        let accounts = lock(&self.accounts);
        let mut rows = accounts.iter();
        let found =
            rows.find(|row| Some(row.person.id) == person_id && row.person.left_at.is_none());
        let found = found.cloned();
        Ok(found.map(|signed_in| self.find_open_brand(token_hash, signed_in)))
    }

    async fn update_session(&self, token_hash: &str, expires_at: DateTime<Utc>) -> Result<bool> {
        let (now, latest) = (Utc::now(), expires_at - Duration::days(1));
        let mut sessions = lock(&self.sessions);
        let found = sessions.iter_mut().find(|row| {
            row.token_hash == token_hash && row.expires_at > now && row.expires_at < latest
        });
        Ok(found.map(|row| row.expires_at = expires_at).is_some())
    }

    async fn delete_session(&self, token_hash: &str) -> Result<()> {
        lock(&self.sessions).retain(|row| row.token_hash != token_hash);
        Ok(())
    }

    async fn save_password(&self, person_id: Uuid, password_hash: &str) -> Result<()> {
        self.save_person(person_id, |person| {
            person.password_hash = password_hash.to_string();
        })?;
        self.delete_person_sessions(person_id);
        lock(&self.links)
            .retain(|row| row.person_id != person_id || row.kind != EmailLinkKind::Reset);
        lock(&self.new_emails).retain(|row| row.person_id != person_id);
        Ok(())
    }

    async fn save_confirmation(&self, person_id: Uuid) -> Result<()> {
        self.save_person(person_id, |person| {
            person.confirmed_at = person.confirmed_at.or_else(|| Some(Utc::now()));
        })
    }

    async fn save_email(&self, person_id: Uuid, email: &str) -> Result<Person> {
        let mut rows = lock(&self.accounts);
        let is_used = |row: &SignedIn| row.person.email == email && row.person.id != person_id;
        if rows.iter().any(is_used) {
            return Err(DomainError::AlreadyExists(email.to_string()));
        }
        let found = rows.iter_mut().find(|row| row.person.id == person_id);
        let account = found.ok_or_else(|| DomainError::NotFound(format!("person {person_id}")))?;
        account.person.email = email.to_string();
        account.tenant.email = email.to_string();
        lock(&self.links).retain(|row| row.person_id != person_id);
        Ok(account.person.clone())
    }

    async fn save_email_link(&self, draft: &EmailLinkDraft) -> Result<()> {
        lock(&self.links).push(draft.clone());
        Ok(())
    }

    async fn take_email_link(&self, kind: EmailLinkKind, token_hash: &str) -> Result<Option<Uuid>> {
        let mut rows = lock(&self.links);
        let found = rows.iter().position(|row| {
            row.kind == kind && row.token_hash == token_hash && row.expires_at > Utc::now()
        });
        Ok(found.map(|position| rows.remove(position).person_id))
    }
}
