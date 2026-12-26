use std::time::Duration;

use async_trait::async_trait;
use lettre::message::header::{ContentType, HeaderName, HeaderValue};
use lettre::message::{Mailbox, MultiPart};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::domain::error::DomainError;
use crate::domain::mail_port::{Mail, Mailer};
use crate::domain::port::Result;

const TIMEOUT: Duration = Duration::from_secs(20);
const STOP_ACTION: &str = "List-Unsubscribe=One-Click";

pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    sender: Mailbox,
    reply_to: Option<Mailbox>,
}

fn parse_mailbox(address: &str, name: &str) -> Result<Mailbox> {
    address
        .parse()
        .map_err(|err| DomainError::InvalidInput(format!("The {name} is not an email: {err}.")))
}

fn list_stop_headers(mail: &Mail) -> Vec<(&'static str, String)> {
    let Some(link) = mail.stop_link.as_deref().filter(|link| link.is_ascii()) else {
        return Vec::new();
    };
    vec![
        ("List-Unsubscribe", format!("<{link}>")),
        ("List-Unsubscribe-Post", STOP_ACTION.to_string()),
    ]
}

impl SmtpMailer {
    pub fn build(smtp_url: &str, sender: &str) -> Result<Self> {
        let builder = AsyncSmtpTransport::<Tokio1Executor>::from_url(smtp_url).map_err(|_| {
            DomainError::InvalidInput(
                "SMTP_URL is not a mail server address. Use smtps://user:password@host:465."
                    .to_string(),
            )
        })?;
        Ok(Self {
            transport: builder.timeout(Some(TIMEOUT)).build(),
            sender: parse_mailbox(sender, "address in MAIL_FROM")?,
            reply_to: None,
        })
    }

    pub fn use_reply_address(self, address: &str) -> Result<Self> {
        let reply_to = Some(parse_mailbox(address, "reply address")?);
        Ok(Self { reply_to, ..self })
    }

    fn build_message(&self, mail: &Mail) -> Result<Message> {
        let reply_to = mail.reply_to.as_deref();
        let reply_to = reply_to.map(|address| parse_mailbox(address, "reply address"));
        let builder = match reply_to.transpose()?.or_else(|| self.reply_to.clone()) {
            Some(address) => Message::builder().reply_to(address),
            None => Message::builder(),
        };
        let builder = builder
            .from(self.sender.clone())
            .to(parse_mailbox(&mail.to, "receiver")?)
            .subject(&mail.subject);
        let text = mail.text.clone();
        let built = match mail.html.clone() {
            Some(html) => builder.multipart(MultiPart::alternative_plain_html(text, html)),
            None => builder.header(ContentType::TEXT_PLAIN).body(text),
        };
        let mut message = built.map_err(|err| {
            DomainError::Internal(anyhow::anyhow!("The email did not build: {err}."))
        })?;
        for (name, value) in list_stop_headers(mail) {
            let name = HeaderName::new_from_ascii_str(name);
            let value = HeaderValue::dangerous_new_pre_encoded(name, value.clone(), value);
            message.headers_mut().insert_raw(value);
        }
        Ok(message)
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send_mail(&self, mail: &Mail) -> Result<()> {
        let message = self.build_message(mail)?;
        self.transport.send(message).await.map_err(|err| {
            DomainError::Internal(anyhow::anyhow!("The mail server refused the email: {err}."))
        })?;
        Ok(())
    }
}
