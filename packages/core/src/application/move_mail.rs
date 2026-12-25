use chrono::NaiveDate;

use crate::domain::mail_port::Mail;
use crate::domain::old_account::MoveNumbers;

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

fn format_count(count: i64) -> String {
    let digits = count.to_string();
    let length = digits.len();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (length - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn join_rows(rows: &[String]) -> String {
    match rows {
        [] => String::new(),
        [one] => one.clone(),
        [first, last] => format!("{first} and {last}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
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
    fn write_numbers(&self) -> String {
        let numbers = &self.numbers;
        let rows = [
            (numbers.drafts, "draft", "drafts"),
            (numbers.planned_posts, "planned post", "planned posts"),
            (numbers.files, "photo or clip", "photos and clips"),
            (numbers.credits, "credit", "credits"),
        ];
        let rows = rows.into_iter().filter(|(count, ..)| *count > 0);
        let rows = rows.map(|(count, one, many)| {
            let name = if count == 1 { one } else { many };
            format!("{} {name}", format_count(count))
        });
        join_rows(&rows.collect::<Vec<_>>())
    }

    fn write_work(&self, title: &str) -> String {
        let mut lines = Vec::new();
        let rows = self.write_numbers();
        lines.push(match (self.team, rows.is_empty()) {
            (_, true) => "Your brand and your login.".to_string(),
            (Some(team), false) => format!("From {team}: {rows}."),
            (None, false) => format!("Your {rows}."),
        });
        if self.bill == BillLine::Same {
            lines.push("You pay the same price, on the same day.".to_string());
        }
        let archive = match self.archived_drafts {
            0 => None,
            1 => Some(
                "1 draft in your archive does not move. Answer this email if you want it."
                    .to_string(),
            ),
            count => Some(format!(
                "The {} drafts in your archive do not move. Answer this email if you want them.",
                format_count(count)
            )),
        };
        lines.extend(archive);
        format!("{title}\n{}\n\n", lines.join("\n"))
    }

    fn write_login(&self) -> &'static str {
        match self.login {
            LoginWay::SamePassword => "Log in there with the same email and password.",
            LoginWay::NewPassword => {
                "Log in there with the same email. Tap \"Set a new password\" there first."
            }
        }
    }

    fn write_news(&self) -> String {
        let mut text = String::new();
        if self.own_channels > 0 {
            text.push_str(
                "What is different\nYou post from your phone. When it is time, we email you a \
                 link with the words and the photo ready.\n\n",
            );
        }
        text.push_str(
            "What is new\nYou see the ads that your competitors pay for, and you make your own \
             post from one.\n\n",
        );
        text
    }

    fn build_text(&self, kind: MoveMailKind) -> String {
        let site = self.site_url.trim_end_matches('/');
        let home = site.split_once("://").map_or(site, |(_, home)| home);
        let (login, news) = (self.write_login(), self.write_news());
        let download = self.work_link;
        let download = download.map(|link| format!("Download my work:\n{link}\n\n"));
        let download = download.unwrap_or_default();
        match kind {
            MoveMailKind::Before(day) => format!(
                "Your work moves with you.\n\nOn {}, Zonehook gets a new name and a new home: \
                 {home}. We move your work for you. {login}\n\n{}{news}See what kilat does:\n\
                 {site}\n\n{download}Do you not want to move, or do you have a question? Answer \
                 this email before {}. A person reads it.\n",
                format_day(day),
                self.write_work("What moves"),
                day.format("%B %-d"),
            ),
            MoveMailKind::Moved => format!(
                "Your work is in kilat.\n\nZonehook has a new name and a new home: {home}. \
                 {login}\n\nLog in to kilat:\n{site}/log-in\n\n{}{news}{download}Do you have a \
                 question, or is something missing? Answer this email. A person reads it.\n",
                self.write_work("What moved"),
            ),
        }
    }

    pub fn build_mail(&self, kind: MoveMailKind) -> Mail {
        let subject = match kind {
            MoveMailKind::Before(day) => format!("Zonehook becomes kilat on {}", format_day(day)),
            MoveMailKind::Moved => "Zonehook is kilat now".to_string(),
        };
        Mail {
            to: self.to.to_string(),
            subject,
            text: self.build_text(kind),
            stop_link: None,
        }
    }
}

#[cfg(test)]
#[path = "move_mail_tests.rs"]
mod tests;
