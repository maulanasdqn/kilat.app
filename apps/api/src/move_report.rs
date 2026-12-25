use std::fmt::Write;

use kilat_core::domain::old_account::{MoveNumbers, OldWorkspace, WaitReason, WaitingWork};
use uuid::Uuid;

use crate::move_counts::{add_numbers, OldTotal, StoppedMove, WaitCount};

#[derive(Debug, Default)]
pub struct MoveReport {
    pub total: OldTotal,
    pub before: MoveNumbers,
    pub after: MoveNumbers,
    pub later: MoveNumbers,
    pub later_workspaces: i64,
    pub own_channels: WaitCount,
    pub second_steps: WaitCount,
    pub missing_places: WaitCount,
    pub waiting: WaitingWork,
    pub new_trials: i64,
    pub moved_workspaces: i64,
    pub no_password: usize,
    pub different: Vec<Uuid>,
    pub lost_files: Vec<String>,
    pub stopped: Vec<(Uuid, StoppedMove)>,
}

type ReportRow = (&'static str, [i64; 3]);

impl MoveReport {
    fn add_later(&mut self, workspace: &OldWorkspace, reasons: &[WaitReason]) {
        let numbers = workspace.count_numbers();
        self.later = add_numbers(self.later, numbers);
        self.later_workspaces += 1;
        for reason in reasons {
            let count = match reason {
                WaitReason::OwnChannel => &mut self.own_channels,
                WaitReason::SecondStep => &mut self.second_steps,
                WaitReason::MissingPlace => &mut self.missing_places,
            };
            count.add(numbers.people);
        }
    }

    fn add_open(&mut self, workspace: &OldWorkspace) {
        self.waiting.empty_drafts += workspace.waiting.empty_drafts;
        self.waiting.archived_drafts += workspace.waiting.archived_drafts;
        self.waiting.channels += workspace.waiting.channels;
        self.new_trials += i64::from(workspace.credits.is_none());
        let people = workspace.list_open_people();
        let missing = people.iter().filter(|one| one.password_hash.is_none());
        self.no_password += missing.count();
    }

    pub fn build(total: OldTotal, old: &[OldWorkspace]) -> Self {
        let mut report = Self {
            total,
            ..Self::default()
        };
        for workspace in old {
            if workspace.is_closed() {
                report.total.workspaces -= 1;
                report.total.closed_workspaces += 1;
                continue;
            }
            report.before = add_numbers(report.before, workspace.count_numbers());
            match workspace.list_wait_reasons().as_slice() {
                [] => report.add_open(workspace),
                reasons => report.add_later(workspace, reasons),
            }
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

    fn list_rows(&self) -> [ReportRow; 9] {
        let (before, later, after) = (self.before, self.later, self.after);
        let total = self.total;
        let plans = before.plans + total.odd_plans;
        [
            (
                "Workspaces",
                [
                    total.workspaces,
                    self.later_workspaces,
                    self.moved_workspaces,
                ],
            ),
            ("People", [total.people, later.people, after.people]),
            ("Brands", [before.brands, later.brands, after.brands]),
            (
                "Credits left",
                [before.credits, later.credits, after.credits],
            ),
            ("Paid plans", [plans, later.plans, after.plans]),
            ("Drafts", [before.drafts, later.drafts, after.drafts]),
            ("Files", [before.files, later.files, after.files]),
            (
                "Planned posts",
                [
                    before.planned_posts,
                    later.planned_posts,
                    after.planned_posts,
                ],
            ),
            (
                "Channels",
                [
                    before.planned_places,
                    later.planned_places,
                    after.planned_places,
                ],
            ),
        ]
    }

    pub fn is_equal(&self) -> bool {
        let is_same = |(_, [old, later, new]): &ReportRow| *old == later + new;
        let is_whole = self.waiting.channels == 0;
        self.list_rows().iter().all(is_same)
            && is_whole
            && self.different.is_empty()
            && self.stopped.is_empty()
    }

    fn list_waits(&self) -> Vec<String> {
        let rules = [
            (self.own_channels, "a channel that posts by itself"),
            (self.second_steps, "a person with a second login step"),
            (
                self.missing_places,
                "a planned post for a channel that kilat does not have",
            ),
        ];
        let found = rules.iter().filter(|(count, _)| count.workspaces > 0);
        let lines = found.map(|(count, text)| {
            let WaitCount { workspaces, people } = count;
            format!("Wait: {workspaces} workspaces with {people} people have {text}")
        });
        lines.collect()
    }

    fn list_notes(&self) -> Vec<String> {
        let total = self.total;
        let waiting = self.waiting;
        let counts = [
            (
                waiting.empty_drafts,
                "drafts have no words in them and did not move",
            ),
            (
                waiting.archived_drafts,
                "drafts from the archive are only in the download",
            ),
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
                self.new_trials,
                "workspaces never used credits and get a new trial",
            ),
        ];
        let found = counts.iter().filter(|(count, _)| *count > 0);
        let mut notes = self.list_waits();
        notes.extend(found.map(|(count, text)| format!("{count} {text}")));
        let stopped = self.stopped.iter();
        notes.extend(stopped.map(|(id, reason)| format!("Workspace {id}: {}", reason.get_text())));
        let lost = self.lost_files.iter();
        notes.extend(lost.map(|key| format!("The folder has no file {key}")));
        let different = self.different.iter();
        notes.extend(different.map(|id| format!("Workspace {id}: the numbers are different")));
        notes
    }

    pub fn format_lines(&self) -> String {
        let mut text = format!(
            "{:<14}{:>10}{:>10}{:>10}\n",
            "", "Zonehook", "Waits", "kilat"
        );
        for (name, [old, later, new]) in self.list_rows() {
            let _ = writeln!(text, "{name:<14}{old:>10}{later:>10}{new:>10}");
        }
        for note in self.list_notes() {
            let _ = writeln!(text, "- {note}");
        }
        let (moved, later) = (self.moved_workspaces, self.later_workspaces);
        let end = match (self.is_equal(), later) {
            (false, _) => "The move is NOT complete. Read the lines above.".to_string(),
            (true, 0) => "The move is complete. All numbers are equal.".to_string(),
            (true, _) => format!("{moved} workspaces moved and {later} wait. Run it again later."),
        };
        text.push_str(&end);
        text
    }
}

#[cfg(test)]
#[path = "move_report_tests.rs"]
mod tests;
