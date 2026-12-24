use std::path::PathBuf;

use async_trait::async_trait;
use chrono::Utc;

use crate::domain::error::DomainError;
use crate::domain::mail_port::{Mail, Mailer};
use crate::domain::port::Result;

pub struct DiskMailer {
    folder: PathBuf,
}

impl DiskMailer {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }
}

#[expect(clippy::needless_pass_by_value)]
fn map_io_error(err: std::io::Error) -> DomainError {
    DomainError::Internal(anyhow::anyhow!(
        "The mail file did not save: {err}. Check the folder in MAIL_DIR."
    ))
}

#[async_trait]
impl Mailer for DiskMailer {
    async fn send_mail(&self, mail: &Mail) -> Result<()> {
        tokio::fs::create_dir_all(&self.folder)
            .await
            .map_err(map_io_error)?;
        let name = format!("{}.txt", Utc::now().format("%Y%m%dT%H%M%S%6f"));
        let text = format!(
            "To: {}\nSubject: {}\n\n{}\n",
            mail.to, mail.subject, mail.text
        );
        tokio::fs::write(self.folder.join(name), text)
            .await
            .map_err(map_io_error)
    }
}
