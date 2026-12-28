use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::local_time::read_day;
use crate::local_time::Day;
use crate::views::day_count::count_days;
use crate::views::day_count::find_today;
use crate::views::day_count::find_week_place;
use crate::views::projects::day_words::is_open;

const LAST_PLACE: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanTime {
    Late,
    Today,
    Week,
    Later,
    Empty,
}

pub const FILTER_TIMES: [PlanTime; 4] = [
    PlanTime::Late,
    PlanTime::Today,
    PlanTime::Week,
    PlanTime::Empty,
];

impl PlanTime {
    pub fn get_name(self) -> &'static str {
        match self {
            Self::Late => "Late",
            Self::Today => "Today",
            Self::Week => "This week",
            Self::Later => "Later",
            Self::Empty => "No day",
        }
    }

    pub fn get_key(self) -> &'static str {
        match self {
            Self::Late => "late",
            Self::Today => "today",
            Self::Week => "week",
            Self::Later => "later",
            Self::Empty => "none",
        }
    }
}

pub fn find_time(key: &str) -> Option<PlanTime> {
    FILTER_TIMES.into_iter().find(|time| time.get_key() == key)
}

fn compare_days(day: Day, today: Day) -> PlanTime {
    let days_left = LAST_PLACE - find_week_place(today).min(LAST_PLACE);
    let last = i64::try_from(days_left).unwrap_or_default();
    match count_days(day) - count_days(today) {
        ..0 => PlanTime::Late,
        0 => PlanTime::Today,
        count if count <= last => PlanTime::Week,
        _ => PlanTime::Later,
    }
}

pub fn find_plan_time(card: &ProjectCard) -> PlanTime {
    let day = card.day.as_deref().and_then(read_day);
    match day.zip(find_today()) {
        Some((day, today)) => compare_days(day, today),
        None if day.is_some() => PlanTime::Later,
        None => PlanTime::Empty,
    }
}

pub fn has_time(wanted: &[PlanTime], project: &Project, card: &ProjectCard) -> bool {
    if wanted.is_empty() {
        return true;
    }
    let time = find_plan_time(card);
    let is_near = time == PlanTime::Today && wanted.contains(&PlanTime::Week);
    is_open(project, card) && (is_near || wanted.contains(&time))
}

#[cfg(test)]
#[path = "plan_time_tests.rs"]
mod tests;
