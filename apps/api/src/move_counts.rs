use kilat_core::domain::old_account::MoveNumbers;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct OldTotal {
    pub workspaces: i64,
    pub closed_workspaces: i64,
    pub people: i64,
    pub closed_people: i64,
    pub people_alone: i64,
    pub odd_plans: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoppedMove {
    Empty,
    Opened,
    EmailInUse,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WaitCount {
    pub workspaces: i64,
    pub people: i64,
}

impl StoppedMove {
    pub fn get_text(self) -> &'static str {
        match self {
            Self::Empty => "no open account in it, but it has a paid plan",
            Self::Opened => "a person opened it on kilat, so this run did not touch it",
            Self::EmailInUse => "an email in it has a kilat account",
        }
    }
}

pub fn add_numbers(sum: MoveNumbers, more: MoveNumbers) -> MoveNumbers {
    MoveNumbers {
        people: sum.people + more.people,
        brands: sum.brands + more.brands,
        credits: sum.credits + more.credits,
        plans: sum.plans + more.plans,
        drafts: sum.drafts + more.drafts,
        files: sum.files + more.files,
        planned_posts: sum.planned_posts + more.planned_posts,
        planned_places: sum.planned_places + more.planned_places,
    }
}

impl WaitCount {
    pub fn add(&mut self, people: i64) {
        self.workspaces += 1;
        self.people += people;
    }
}
