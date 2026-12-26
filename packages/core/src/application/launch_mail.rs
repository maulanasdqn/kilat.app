use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const SUBJECT: &str = "kilat is open";
const REASON: &str = "You asked us to tell you. See the ads that last in your market, \
    and post your own version today";
const LAST_LINE: &str = "This is the only email. We delete your address now";

fn format_trial(trial_days: Option<i64>) -> String {
    match trial_days {
        Some(1) => "1 day free. No card".to_string(),
        Some(days) => format!("{days} days free. No card"),
        None => "No card".to_string(),
    }
}

pub fn build_launch_mail(to: &str, link: String, trial_days: Option<i64>) -> Mail {
    let trial = format_trial(trial_days);
    MailPage::default()
        .add_part(MailPart::Title(SUBJECT.to_string()))
        .add_part(MailPart::Text(REASON.to_string()))
        .add_part(MailPart::Button(MailLink::new("Start now", link)))
        .add_part(MailPart::Text(trial))
        .add_part(MailPart::End(LAST_LINE.to_string()))
        .build_mail(to, SUBJECT)
}

#[cfg(test)]
#[path = "launch_mail_tests.rs"]
mod tests;
