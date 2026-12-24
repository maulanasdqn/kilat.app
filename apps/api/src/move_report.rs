use std::fmt::Write;

use kilat_core::domain::old_account::{MoveNumbers, OldWorkspace, WaitingWork};
use serde::Deserialize;
use uuid::Uuid;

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

#[derive(Debug, Default)]
pub struct MoveReport {
    pub total: OldTotal,
    pub before: MoveNumbers,
    pub after: MoveNumbers,
    pub waiting: WaitingWork,
    pub moved_workspaces: i64,
    pub no_password: usize,
    pub second_steps: usize,
    pub different: Vec<Uuid>,
    pub stopped: Vec<(Uuid, StoppedMove)>,
}

impl StoppedMove {
    fn get_text(self) -> &'static str {
        match self {
            Self::Empty => "no open account in it",
            Self::Opened => "a person opened it on kilat, so this run did not touch it",
            Self::EmailInUse => "an email in it has a kilat account",
        }
    }
}

fn add_numbers(sum: MoveNumbers, more: MoveNumbers) -> MoveNumbers {
    MoveNumbers {
        people: sum.people + more.people,
        brands: sum.brands + more.brands,
        credits: sum.credits + more.credits,
        plans: sum.plans + more.plans,
    }
}

impl MoveReport {
    pub fn build(total: OldTotal, old: &[OldWorkspace]) -> Self {
        let mut report = Self {
            total,
            ..Self::default()
        };
        for workspace in old {
            let people = workspace.list_open_people();
            report.before = add_numbers(report.before, workspace.count_numbers());
            report.waiting.drafts += workspace.waiting.drafts;
            report.waiting.planned_posts += workspace.waiting.planned_posts;
            report.waiting.channels += workspace.waiting.channels;
            let missing = people.iter().filter(|one| one.password_hash.is_none());
            report.no_password += missing.count();
            report.second_steps += people.iter().filter(|one| one.has_second_step).count();
        }
        report
    }

    pub fn add_moved(&mut self, old: &OldWorkspace, after: MoveNumbers) {
        self.moved_workspaces += 1;
        self.after = add_numbers(self.after, after);
        if after != old.count_numbers() {
            self.different.push(old.id);
        }
    }

    fn list_rows(&self) -> [(&'static str, i64, i64); 5] {
        let (before, after) = (self.before, self.after);
        [
            ("Workspaces", self.total.workspaces, self.moved_workspaces),
            ("People", self.total.people, after.people),
            ("Brands", before.brands, after.brands),
            ("Credits left", before.credits, after.credits),
            (
                "Paid plans",
                before.plans + self.total.odd_plans,
                after.plans,
            ),
        ]
    }

    pub fn is_equal(&self) -> bool {
        let is_same = self.list_rows().iter().all(|(_, old, new)| old == new);
        let is_whole = self.waiting == WaitingWork::default();
        is_same && is_whole && self.different.is_empty() && self.stopped.is_empty()
    }

    fn list_notes(&self) -> Vec<String> {
        let total = self.total;
        let waiting = self.waiting;
        let counts = [
            (waiting.drafts, "drafts did not move"),
            (waiting.planned_posts, "planned posts did not move"),
            (waiting.channels, "connected channels did not move"),
            (total.people_alone, "people have no workspace"),
            (
                total.odd_plans,
                "paid plans have a price that kilat does not sell",
            ),
            (total.closed_people, "closed accounts did not move"),
            (total.closed_workspaces, "closed workspaces did not move"),
            (
                self.no_password as i64,
                "people have no password and must set one",
            ),
            (
                self.second_steps as i64,
                "people use a second login step, which kilat does not have",
            ),
        ];
        let found = counts.iter().filter(|(count, _)| *count > 0);
        let mut notes: Vec<String> = found
            .map(|(count, text)| format!("{count} {text}"))
            .collect();
        let stopped = self.stopped.iter();
        notes.extend(stopped.map(|(id, reason)| format!("Workspace {id}: {}", reason.get_text())));
        let different = self.different.iter();
        notes.extend(different.map(|id| format!("Workspace {id}: the numbers are different")));
        notes
    }

    pub fn format_lines(&self) -> String {
        let mut text = format!("{:<14}{:>10}{:>10}\n", "", "Zonehook", "kilat");
        for (name, old, new) in self.list_rows() {
            let _ = writeln!(text, "{name:<14}{old:>10}{new:>10}");
        }
        for note in self.list_notes() {
            let _ = writeln!(text, "- {note}");
        }
        text.push_str(if self.is_equal() {
            "The move is complete. All numbers are equal."
        } else {
            "The move is NOT complete. Read the lines above."
        });
        text
    }
}

#[cfg(test)]
#[path = "move_report_tests.rs"]
mod tests;
