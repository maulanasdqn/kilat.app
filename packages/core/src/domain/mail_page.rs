use super::mail_html::build_html;
use super::mail_port::Mail;

pub(super) const STOP_LABEL: &str = "Stop this email";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailLink {
    pub label: String,
    pub link: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailRow {
    pub picture: Option<String>,
    pub title: String,
    pub text: String,
    pub action: MailLink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailOffer {
    pub title: String,
    pub text: String,
    pub action: MailLink,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailPart {
    Title(String),
    Heading(String),
    Text(String),
    Section { title: String, text: String },
    Panel { title: String, text: String },
    Picture(String),
    Pictures(Vec<String>),
    Offer(MailOffer),
    Next(MailOffer),
    Link(MailLink),
    Button(MailLink),
    Second(MailLink),
    FirstRow(MailRow),
    Row(MailRow),
    Line { title: String, action: MailLink },
    Note(String),
    End(String),
    Stop(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MailPage {
    pub parts: Vec<MailPart>,
}

impl MailLink {
    pub fn new(label: impl Into<String>, link: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            link: link.into(),
        }
    }

    fn write_text(&self) -> String {
        format!("{}:\n{}", self.label, self.link)
    }
}

impl MailRow {
    fn write_text(&self) -> String {
        format!(
            "{}\n{}\n{}",
            self.title,
            self.text,
            self.action.write_text()
        )
    }
}

impl MailPart {
    fn write_text(&self) -> Option<String> {
        match self {
            Self::Picture(_) | Self::Pictures(_) => None,
            Self::Title(text)
            | Self::Heading(text)
            | Self::Text(text)
            | Self::Note(text)
            | Self::End(text) => Some(text.clone()),
            Self::Section { title, text } | Self::Panel { title, text } => {
                Some(format!("{title}\n{text}"))
            }
            Self::Offer(offer) => Some(format!(
                "{}\n{}\n{}",
                offer.title,
                offer.text,
                offer.action.write_text()
            )),
            Self::Next(offer) => Some(format!(
                "{}\n{}\n{}",
                offer.text,
                offer.title,
                offer.action.write_text()
            )),
            Self::Button(link) | Self::Second(link) | Self::Link(link) => Some(link.write_text()),
            Self::FirstRow(row) | Self::Row(row) => Some(row.write_text()),
            Self::Line { title, action } => Some(format!("{title}\n{}", action.write_text())),
            Self::Stop(link) => Some(format!("{STOP_LABEL}: {link}")),
        }
    }
}

impl MailPage {
    #[must_use]
    pub fn add_part(mut self, part: MailPart) -> Self {
        self.parts.push(part);
        self
    }

    #[must_use]
    pub fn add_parts(mut self, parts: impl IntoIterator<Item = MailPart>) -> Self {
        self.parts.extend(parts);
        self
    }

    pub fn write_text(&self) -> String {
        let blocks = self.parts.iter().filter_map(MailPart::write_text);
        format!("{}\n", blocks.collect::<Vec<_>>().join("\n\n"))
    }

    pub fn build_mail(&self, to: &str, subject: &str) -> Mail {
        Mail {
            to: to.to_string(),
            subject: subject.to_string(),
            text: self.write_text(),
            html: Some(build_html(subject, &self.parts)),
            stop_link: None,
            reply_to: None,
        }
    }
}

#[cfg(test)]
#[path = "mail_page_tests.rs"]
mod tests;
