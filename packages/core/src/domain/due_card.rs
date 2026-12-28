use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use uuid::Uuid;

use super::project::{Project, ProjectTemplate, StatusType};
use super::project_card::ProjectCard;

const CENTS: i64 = 100;
const GROUP: usize = 3;
const NEAR_DAYS: i64 = 180;

#[derive(Debug, Clone)]
pub struct DueCard {
    pub project: Project,
    pub card: ProjectCard,
    pub status: String,
    pub days_late: i64,
    pub moved_days: i64,
}

fn write_groups(whole: i64) -> String {
    let digits = whole.to_string();
    let count = digits.len();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (count - place).is_multiple_of(GROUP) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn format_card_value(cents: i64, currency: &str) -> String {
    let rest = cents % CENTS;
    let whole = write_groups(cents / CENTS);
    let amount = if rest == 0 {
        whole
    } else {
        format!("{whole}.{rest:02}")
    };
    match currency {
        "USD" => format!("${amount}"),
        "EUR" => format!("€{amount}"),
        "GBP" => format!("£{amount}"),
        _ => format!("{amount} {currency}"),
    }
}

pub fn format_card_day(day: NaiveDate, today: NaiveDate) -> String {
    let is_near = (day - today).num_days().abs() <= NEAR_DAYS;
    let text = day.format("%B %-d").to_string();
    if is_near {
        return text;
    }
    format!("{text}, {}", day.year())
}

fn format_days(count: i64) -> String {
    let name = if count == 1 { "day" } else { "days" };
    format!("{count} {name}")
}

fn format_past(days: i64) -> String {
    match days {
        ..1 => "today".to_string(),
        1 => "yesterday".to_string(),
        days => format!("{} ago", format_days(days)),
    }
}

impl Project {
    pub fn find_done_status(&self) -> Option<Uuid> {
        let mut statuses = self.statuses.iter();
        let done = statuses.find(|status| status.status_type == StatusType::Done);
        let has_end = self.template == ProjectTemplate::Development;
        done.filter(|_| has_end).map(|status| status.id)
    }
}

impl DueCard {
    pub fn build(
        (project, card): (&Project, ProjectCard),
        (zone, now): (Tz, DateTime<Utc>),
    ) -> Option<Self> {
        let status = project.find_status(card.status_id)?;
        let is_open = status.status_type.is_open() && project.archived_at.is_none();
        let today = now.with_timezone(&zone).date_naive();
        let moved = card.moved_at.with_timezone(&zone).date_naive();
        let days_late = (today - card.fields.day?).num_days();
        (is_open && days_late >= 0).then(|| Self {
            status: status.name.clone(),
            moved_days: (today - moved).num_days(),
            days_late,
            project: project.clone(),
            card,
        })
    }

    pub fn build_key(&self) -> String {
        let day = self.card.fields.day.unwrap_or_default();
        format!("card:{}:{day}", self.card.id)
    }

    pub fn format_late(&self) -> Option<String> {
        (self.days_late > 0).then(|| format!("{} late", format_days(self.days_late)))
    }

    fn format_step(&self) -> String {
        let is_sales = self.project.template == ProjectTemplate::Sales;
        let past = format_past(self.moved_days);
        match self.status.as_str() {
            "Emailed" if is_sales => format!("You emailed them {past}"),
            "Replied" if is_sales => format!("They replied {past}"),
            status if self.moved_days > 1 => {
                format!("In {status} for {}", format_days(self.moved_days))
            }
            status if self.moved_days == 1 => format!("In {status} since yesterday"),
            status => format!("In {status}"),
        }
    }

    pub fn format_detail(&self) -> String {
        let step = self.format_step();
        let value = self.card.fields.value;
        let value = value.map(|value| format_card_value(value, &self.project.currency));
        value.map_or(step.clone(), |value| format!("{step}, {value}"))
    }
}

impl ProjectCard {
    pub fn build_path(&self) -> String {
        format!("/projects/{}?card={}", self.project_id, self.number)
    }
}

#[cfg(test)]
#[path = "due_card_tests.rs"]
pub(crate) mod tests;
