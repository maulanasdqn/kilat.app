use std::sync::Mutex;

use async_trait::async_trait;

use super::lock;
use crate::domain::error::DomainError;
use crate::domain::mail_links::find_unknown_link;
use crate::domain::mail_port::{Mail, Mailer};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryMailer {
    mails: Mutex<Vec<Mail>>,
}

impl MemoryMailer {
    pub fn list_mails(&self) -> Vec<Mail> {
        lock(&self.mails).clone()
    }
}

#[async_trait]
impl Mailer for MemoryMailer {
    async fn send_mail(&self, mail: &Mail) -> Result<()> {
        if let Some(link) = find_unknown_link(mail) {
            let text = format!("The page of this link is not in mail_pages.tsv: {link}");
            return Err(DomainError::InvalidInput(text));
        }
        lock(&self.mails).push(mail.clone());
        Ok(())
    }
}
