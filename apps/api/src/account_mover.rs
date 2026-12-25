use std::path::Path;

use kilat_core::adapter::surreal::SurrealMoveRepository;
use kilat_core::application::account_move::build_moved;
use kilat_core::domain::old_account::{MoveResult, OldWorkspace};

use crate::move_counts::{OldTotal, StoppedMove};
use crate::move_report::MoveReport;

const WORKSPACES: &str = "workspaces.jsonl";
const NUMBERS: &str = "numbers.json";

pub struct AccountMover {
    moves: SurrealMoveRepository,
}

fn read_file(folder: &Path, name: &str) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(folder.join(name));
    text.map_err(|err| anyhow::anyhow!("The export has no file {name}: {err}."))
}

pub fn read_old_workspaces(folder: &Path) -> anyhow::Result<Vec<OldWorkspace>> {
    let text = read_file(folder, WORKSPACES)?;
    let lines = text.lines().enumerate();
    let lines = lines.filter(|(_, line)| !line.trim().is_empty());
    let rows = lines.map(|(place, line)| {
        let line_number = place + 1;
        serde_json::from_str(line)
            .map_err(|err| anyhow::anyhow!("Line {line_number} of {WORKSPACES} is wrong: {err}."))
    });
    rows.collect()
}

pub fn read_old_total(folder: &Path) -> anyhow::Result<OldTotal> {
    let text = read_file(folder, NUMBERS)?;
    serde_json::from_str(&text).map_err(|err| anyhow::anyhow!("{NUMBERS} is wrong: {err}."))
}

impl AccountMover {
    pub fn new(moves: SurrealMoveRepository) -> Self {
        Self { moves }
    }

    async fn move_workspace(&self, old: &OldWorkspace) -> anyhow::Result<Option<StoppedMove>> {
        let Some(moved) = build_moved(old) else {
            return Ok(Some(StoppedMove::Empty));
        };
        Ok(match self.moves.save_workspace(&moved).await? {
            MoveResult::Moved => None,
            MoveResult::Opened => Some(StoppedMove::Opened),
            MoveResult::EmailInUse => Some(StoppedMove::EmailInUse),
        })
    }

    pub async fn move_workspaces(
        &self,
        old: &[OldWorkspace],
        total: OldTotal,
    ) -> anyhow::Result<MoveReport> {
        let mut report = MoveReport::build(total, old);
        let open = |workspace: &&OldWorkspace| {
            !workspace.is_closed() && workspace.list_wait_reasons().is_empty()
        };
        for workspace in old.iter().filter(open) {
            match self.move_workspace(workspace).await? {
                None => {
                    let numbers = self.moves.count_numbers(workspace.id).await?;
                    report.add_moved(workspace, numbers);
                }
                Some(reason) => report.stopped.push((workspace.id, reason)),
            }
        }
        Ok(report)
    }
}
