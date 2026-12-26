use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

pub fn build_invite_mail(to: &str, (sender, brand): (&str, &str), link: &str) -> Mail {
    let subject = format!("Make posts for {brand} with kilat");
    let text = format!("{sender} wants you in the team of {brand}. You make and plan the posts together, and you pay nothing");
    MailPage::default()
        .add_part(MailPart::Title(subject.clone()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::Button(MailLink::new("Join the team", link)))
        .add_part(MailPart::Note(
            "The link works for 7 days, one time".to_string(),
        ))
        .add_part(MailPart::End(format!(
            "You do not know {sender}? Then do nothing"
        )))
        .build_mail(to, &subject)
}

pub fn build_join_mail(to: &str, (person, brand): (&str, &str), link: &str) -> Mail {
    let subject = format!("{person} is in your team now");
    let text = format!("You and {person} can make and plan posts for {brand} together");
    MailPage::default()
        .add_part(MailPart::Title(subject.clone()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::Button(MailLink::new("See your team", link)))
        .add_part(MailPart::End(
            "You get this email because you sent the invite".to_string(),
        ))
        .build_mail(to, &subject)
}

pub fn build_end_mail(to: &str, brand: &str) -> Mail {
    let subject = format!("You are not in the team of {brand} now");
    MailPage::default()
        .add_part(MailPart::Title(subject.clone()))
        .add_part(MailPart::Text(format!(
            "You cannot open {brand} in kilat. The posts that you made stay with {brand}"
        )))
        .add_part(MailPart::End(
            "Your account with this email stays".to_string(),
        ))
        .build_mail(to, &subject)
}

#[cfg(test)]
#[path = "team_mail_tests.rs"]
mod tests;
