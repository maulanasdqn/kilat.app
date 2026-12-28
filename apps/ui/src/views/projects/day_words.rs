use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::local_time::read_day;
use crate::local_time::Day;
use crate::views::dates::format_day;
use crate::views::day_count::count_days;
use crate::views::day_count::find_today;

const NEAR_DAYS: i64 = 180;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayTurn {
    Late,
    Today,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayWords {
    pub text: String,
    pub detail: Option<String>,
    pub turn: DayTurn,
}

impl DayTurn {
    pub fn get_look(self) -> &'static str {
        match self {
            Self::Late => "font-semibold text-destructive",
            Self::Today => "font-semibold text-brand",
            Self::Other => "text-foreground/85",
        }
    }
}

impl DayWords {
    pub fn format_full(&self) -> String {
        match &self.detail {
            Some(detail) => format!("{detail}, {}", self.text),
            None => self.text.clone(),
        }
    }
}

fn format_count(count: i64) -> String {
    let name = if count == 1 { "day" } else { "days" };
    format!("{count} {name}")
}

pub fn format_plan_day(day: Day, today: Day) -> String {
    let is_near = (count_days(day) - count_days(today)).abs() <= NEAR_DAYS;
    let year = if is_near { day.year } else { today.year };
    format_day(day, Some(year)).unwrap_or_default()
}

fn build_words((day, today): (Day, Day), is_open: bool) -> DayWords {
    let date = format_plan_day(day, today);
    let count = count_days(day) - count_days(today);
    let (text, detail, turn) = match count {
        ..0 if is_open => {
            let text = format!("{} late", format_count(-count));
            (text, Some(date), DayTurn::Late)
        }
        0 if is_open => ("Today".to_string(), None, DayTurn::Today),
        1 if is_open => ("Tomorrow".to_string(), None, DayTurn::Other),
        _ => (date, None, DayTurn::Other),
    };
    DayWords { text, detail, turn }
}

pub fn is_open(project: &Project, card: &ProjectCard) -> bool {
    let status = project.find_status(&card.status_id);
    status.is_some_and(|status| status.status_type.is_open())
}

pub fn find_day_words(project: &Project, card: &ProjectCard) -> Option<DayWords> {
    let day = read_day(card.day.as_ref()?)?;
    let today = find_today().unwrap_or(day);
    Some(build_words((day, today), is_open(project, card)))
}

pub fn format_card_day(project: &Project, card: &ProjectCard) -> Option<String> {
    let words = find_day_words(project, card)?;
    let days = card.day.as_ref().and_then(|day| read_day(day));
    let count = days
        .zip(find_today())
        .map(|(day, today)| count_days(day) - count_days(today));
    let count = count.filter(|count| *count > 1 && is_open(project, card));
    Some(match count {
        Some(count) => format!("{}, in {}", words.text, format_count(count)),
        None => words.format_full(),
    })
}

pub struct PlanWords {
    pub name: &'static str,
    pub title: &'static str,
    pub save: &'static str,
}

pub fn get_plan_words(template: ProjectTemplate) -> &'static PlanWords {
    match template {
        ProjectTemplate::Sales => &PlanWords {
            name: "Follow-up",
            title: "When do you follow up?",
            save: "Follow up on",
        },
        ProjectTemplate::Development => &PlanWords {
            name: "Due",
            title: "When is it due?",
            save: "Make it due on",
        },
    }
}

#[cfg(test)]
#[path = "day_words_tests.rs"]
mod tests;
