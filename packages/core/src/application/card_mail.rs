use chrono::{DateTime, Utc};
use chrono_tz::Tz;

use super::post_mail::Letter;
use crate::domain::due_card::{format_card_day, format_card_value, DueCard};
use crate::domain::mail_page::{MailLink, MailPage, MailPart, MailRow};
use crate::domain::mail_port::Mail;
use crate::domain::project::{Project, ProjectTemplate};
use crate::domain::project_card::ProjectCard;

const MAX_ROWS: usize = 10;
const OPEN: &str = "Open the card";
const WORK_END: &str =
    "You get this email because a person of your team gave you work. You can stop it in Settings";

#[derive(Debug, Clone)]
pub struct GivenCard {
    pub project: Project,
    pub card: ProjectCard,
    pub from: Option<String>,
}

impl GivenCard {
    fn format_sender(&self) -> String {
        let from = self.from.as_deref().unwrap_or("A person of your team");
        let kind = match self.project.template {
            ProjectTemplate::Sales => "company",
            ProjectTemplate::Development => "issue",
        };
        format!("{from} gave you this {kind} in {}", self.project.name)
    }

    fn format_state(&self) -> String {
        let status = self.project.find_status(self.card.status_id);
        let status = status.map(|status| status.name.clone());
        let value = self.card.fields.value;
        let value = value.map(|value| format_card_value(value, &self.project.currency));
        let parts: Vec<String> = status.into_iter().chain(value).collect();
        parts.join(", ")
    }

    fn format_day(&self, (zone, now): (Tz, DateTime<Utc>)) -> Option<String> {
        let today = now.with_timezone(&zone).date_naive();
        let day = format_card_day(self.card.fields.day?, today);
        Some(match self.project.template {
            ProjectTemplate::Sales => format!("Follow up on {day}"),
            ProjectTemplate::Development => format!("Due on {day}"),
        })
    }

    fn format_plan(&self, moment: (Tz, DateTime<Utc>)) -> String {
        let state = self.format_state();
        match self.format_day(moment) {
            Some(day) => format!("{state}. {day}"),
            None => state,
        }
    }
}

pub(super) fn format_more(count: usize) -> Option<MailPart> {
    let text = match count {
        0 => return None,
        1 => "And 1 more card".to_string(),
        count => format!("And {count} more cards"),
    };
    Some(MailPart::Text(text))
}

impl Letter {
    fn build_card_link(&self, card: &ProjectCard) -> MailLink {
        MailLink::new(OPEN, format!("{}{}", self.site_url, card.build_path()))
    }

    fn build_due_row(&self, due: &DueCard) -> MailRow {
        let detail = due.format_detail();
        let late = due.format_late();
        MailRow {
            picture: None,
            title: due.card.fields.title.clone(),
            text: late.map_or(detail.clone(), |late| format!("{late}. {detail}")),
            action: self.build_card_link(&due.card),
        }
    }

    pub(super) fn build_due_parts(&self, cards: &[DueCard], is_first: bool) -> Vec<MailPart> {
        let rows = cards.iter().take(MAX_ROWS).enumerate();
        let parts = rows.map(|(place, due)| {
            let row = self.build_due_row(due);
            if is_first && place == 0 {
                return MailPart::FirstRow(row);
            }
            MailPart::Row(row)
        });
        parts
            .chain(format_more(cards.len().saturating_sub(MAX_ROWS)))
            .collect()
    }

    fn build_given_row(&self, given: &GivenCard, moment: (Tz, DateTime<Utc>)) -> MailPart {
        MailPart::Row(MailRow {
            picture: None,
            title: given.card.fields.title.clone(),
            text: format!("{}. {}", given.format_sender(), given.format_plan(moment)),
            action: self.build_card_link(&given.card),
        })
    }

    pub fn build_given_mail(
        &self,
        cards: &[GivenCard],
        moment: (Tz, DateTime<Utc>),
    ) -> Option<Mail> {
        let (first, others) = cards.split_first()?;
        let title = &first.card.fields.title;
        let count = others.len();
        let page = if count == 0 {
            MailPage::default()
                .add_part(MailPart::Title(format!("{title} is yours now")))
                .add_part(MailPart::Text(first.format_sender()))
                .add_part(MailPart::Panel {
                    title: title.clone(),
                    text: first.format_plan(moment),
                })
                .add_part(MailPart::Button(self.build_card_link(&first.card)))
        } else {
            let rows = cards.iter().take(MAX_ROWS);
            MailPage::default()
                .add_part(MailPart::Title(format!(
                    "{} cards are yours now",
                    count + 1
                )))
                .add_parts(rows.map(|given| self.build_given_row(given, moment)))
                .add_parts(format_more(cards.len().saturating_sub(MAX_ROWS)))
        };
        let subject = match count {
            0 => format!("{title} is yours now"),
            count => format!("{title} and {count} more are yours now"),
        };
        let page = page.add_part(MailPart::End(WORK_END.to_string()));
        Some(self.build_mail(&subject, page))
    }
}

#[cfg(test)]
#[path = "card_mail_tests.rs"]
mod tests;
