use chrono::NaiveDate;

use super::move_numbers::{format_count, format_numbers};
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::old_account::MoveNumbers;

const PHONE_POSTS: &str =
    "You post from your phone. When it is time, we email you a link with the \
                           words and the photo ready";
const NEWS: &str = "You see the ads that your competitors pay for, and you make your own post \
                    from one";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveMailKind {
    Before(NaiveDate),
    Moved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BillLine {
    Same,
    Nothing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginWay {
    SamePassword,
    NewPassword,
    SecondStep,
}

#[derive(Debug, Clone)]
pub struct MoveLetter<'a> {
    pub to: &'a str,
    pub site_url: &'a str,
    pub work_link: Option<&'a str>,
    pub team: Option<&'a str>,
    pub numbers: MoveNumbers,
    pub own_channels: i64,
    pub archived_drafts: i64,
    pub bill: BillLine,
    pub login: LoginWay,
}

fn format_day(day: NaiveDate) -> String {
    day.format("%A, %B %-d").to_string()
}

fn write_end(kind: MoveMailKind) -> String {
    match kind {
        MoveMailKind::Before(day) => format!(
            "Do you not want to move, or do you have a question? Answer this email before {}. A \
             person reads it",
            day.format("%B %-d")
        ),
        MoveMailKind::Moved => {
            "Do you have a question, or is something missing? Answer this email. A person reads it"
                .to_string()
        }
    }
}

impl MoveMailKind {
    pub fn get_key(self) -> &'static str {
        match self {
            Self::Before(_) => "before",
            Self::Moved => "moved",
        }
    }
}

impl MoveLetter<'_> {
    fn write_work(&self) -> String {
        let mut lines = Vec::new();
        let rows = format_numbers(&self.numbers);
        lines.push(match (self.team, rows.is_empty()) {
            (_, true) => "Your brand and your login".to_string(),
            (Some(team), false) => format!("From {team}: {rows}"),
            (None, false) => format!("Your {rows}"),
        });
        if self.bill == BillLine::Same {
            lines.push("You pay the same price, on the same day".to_string());
        }
        let archive = match self.archived_drafts {
            0 => None,
            1 => Some("1 draft in your archive is only in \"Download my work\"".to_string()),
            count => Some(format!(
                "The {} drafts in your archive are only in \"Download my work\"",
                format_count(count)
            )),
        };
        lines.extend(archive.filter(|_| self.work_link.is_some()));
        lines.join("\n")
    }

    fn write_login(&self) -> &'static str {
        match self.login {
            LoginWay::SamePassword => "Log in there with the same email and password",
            LoginWay::NewPassword => {
                "Log in there with the same email. Tap \"Set a new password\" there first"
            }
            LoginWay::SecondStep => {
                "Your code app does not move with you. Log in there with the same email. Tap \"Set a \
                 new password\" there first. Then open \"Your account\" in Settings, and turn on the \
                 second step to log in again"
            }
        }
    }

    fn list_news(&self) -> Vec<MailPart> {
        let news = MailPart::Section {
            title: "What is new".to_string(),
            text: NEWS.to_string(),
        };
        if self.own_channels == 0 {
            return vec![news];
        }
        let change = MailPart::Section {
            title: "What is different".to_string(),
            text: PHONE_POSTS.to_string(),
        };
        vec![change, news]
    }

    fn write_text(&self, kind: MoveMailKind) -> String {
        let site = self.site_url.trim_end_matches('/');
        let home = site.split_once("://").map_or(site, |(_, home)| home);
        let login = self.write_login();
        match kind {
            MoveMailKind::Before(day) => format!(
                "On {}, Zonehook gets a new name and a new home: {home}. We move your work for \
                 you. {login}",
                format_day(day)
            ),
            MoveMailKind::Moved => {
                format!("Zonehook has a new name and a new home: {home}. {login}")
            }
        }
    }

    fn build_button(&self, kind: MoveMailKind) -> MailPart {
        let site = self.site_url.trim_end_matches('/');
        MailPart::Button(match kind {
            MoveMailKind::Before(_) => MailLink::new("See what kilat does", site),
            MoveMailKind::Moved => MailLink::new("Log in to kilat", format!("{site}/log-in")),
        })
    }

    pub fn build_mail(&self, kind: MoveMailKind) -> Mail {
        let subject = match kind {
            MoveMailKind::Before(day) => format!("Zonehook becomes kilat on {}", format_day(day)),
            MoveMailKind::Moved => "Zonehook is kilat now".to_string(),
        };
        let (title, name) = match kind {
            MoveMailKind::Before(_) => ("Your work moves with you", "What moves"),
            MoveMailKind::Moved => ("Your work is in kilat", "What moved"),
        };
        let work = MailPart::Panel {
            title: name.to_string(),
            text: self.write_work(),
        };
        let download = |link| MailPart::Second(MailLink::new("Download my work", link));
        MailPage::default()
            .add_part(MailPart::Title(title.to_string()))
            .add_part(MailPart::Text(self.write_text(kind)))
            .add_part(work)
            .add_parts(self.list_news())
            .add_part(self.build_button(kind))
            .add_parts(self.work_link.map(download))
            .add_part(MailPart::End(write_end(kind)))
            .build_mail(self.to, &subject)
    }
}

#[cfg(test)]
#[path = "move_mail_tests.rs"]
mod tests;
