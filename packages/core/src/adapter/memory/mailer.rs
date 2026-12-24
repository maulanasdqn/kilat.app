use std::sync::Mutex;

use async_trait::async_trait;

use super::lock;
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
        lock(&self.mails).push(mail.clone());
        Ok(())
    }
}
