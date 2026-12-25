use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::account_port::AccountRepository;
use crate::domain::email_change::{EmailChangeRepository, NewEmailDraft, SavedEmail};
use crate::domain::port::Result;

impl MemoryAccountRepository {
    fn find_new_email(&self, person_id: Uuid, token_hash: &str) -> Option<String> {
        let drafts = lock(&self.new_emails);
        let mut rows = drafts.iter().filter(|row| row.person_id == person_id);
        let found = rows.find(|row| row.token_hash == token_hash && row.expires_at > Utc::now());
        found.map(|row| row.email.clone())
    }
}

#[async_trait]
impl EmailChangeRepository for MemoryAccountRepository {
    async fn save_new_email(&self, draft: &NewEmailDraft) -> Result<()> {
        let mut rows = lock(&self.new_emails);
        rows.retain(|row| row.person_id != draft.person_id);
        rows.push(draft.clone());
        Ok(())
    }

    async fn use_new_email(&self, person_id: Uuid, token_hash: &str) -> Result<Option<SavedEmail>> {
        let Some(email) = self.find_new_email(person_id, token_hash) else {
            return Ok(None);
        };
        let (old_email, account_id) = {
            let rows = lock(&self.accounts);
            let mut found = rows.iter().filter(|row| row.person.id == person_id);
            let row = found.next();
            row.map(|row| (row.person.email.clone(), Some(row.tenant.id)))
                .unwrap_or_default()
        };
        self.save_email(person_id, &email).await?;
        self.save_confirmation(person_id).await?;
        lock(&self.new_emails).retain(|row| row.person_id != person_id);
        Ok(Some(SavedEmail {
            old_email,
            email,
            account_id,
        }))
    }
}
