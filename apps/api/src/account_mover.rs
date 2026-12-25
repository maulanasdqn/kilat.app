use std::path::Path;

use kilat_core::adapter::surreal::SurrealMoveRepository;
use kilat_core::application::account_move::build_moved;
use kilat_core::application::draft_move::{build_moved_posts, MovedFiles};
use kilat_core::domain::media::MEDIA_PATH;
use kilat_core::domain::old_account::{MoveResult, OldWorkspace};

use crate::file_mover::FileMover;
use crate::move_counts::{OldTotal, StoppedMove};
use crate::move_report::MoveReport;

const WORKSPACES: &str = "workspaces.jsonl";
const NUMBERS: &str = "numbers.json";

pub struct AccountMover {
    moves: SurrealMoveRepository,
    files: FileMover,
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

fn find_stop(result: MoveResult) -> Option<StoppedMove> {
    match result {
        MoveResult::Moved => None,
        MoveResult::Opened => Some(StoppedMove::Opened),
        MoveResult::EmailInUse => Some(StoppedMove::EmailInUse),
    }
}

fn find_logo(old: &OldWorkspace, files: &MovedFiles) -> Option<String> {
    let logo = files.get(old.brand.as_ref()?.logo.as_ref()?)?;
    Some(format!("{MEDIA_PATH}{}", logo.key))
}

impl AccountMover {
    pub fn new(moves: SurrealMoveRepository, files: FileMover) -> Self {
        Self { moves, files }
    }

    async fn move_workspace(
        &self,
        old: &OldWorkspace,
        report: &mut MoveReport,
    ) -> anyhow::Result<Option<StoppedMove>> {
        let Some(mut moved) = build_moved(old) else {
            return Ok(Some(StoppedMove::Empty));
        };
        if let Some(reason) = find_stop(self.moves.find_result(&moved).await?) {
            return Ok(Some(reason));
        }
        let keys = old.list_files();
        let files = self.files.move_files(&keys).await?;
        let lost = keys.into_iter().filter(|key| !files.contains_key(*key));
        report.lost_files.extend(lost.map(str::to_string));
        let posts = build_moved_posts(old, &files);
        self.moves.save_posts(old.id, &posts).await?;
        if let Some(brand) = moved.brand.as_mut() {
            brand.logo_url = find_logo(old, &files);
        }
        Ok(find_stop(self.moves.save_workspace(&moved).await?))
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
            match self.move_workspace(workspace, &mut report).await? {
                None => {
                    let numbers = self.moves.count_numbers(workspace.id).await?;
                    self.moves.save_numbers(workspace.id, numbers).await?;
                    report.add_moved(workspace, numbers);
                }
                Some(reason) => report.stopped.push((workspace.id, reason)),
            }
        }
        Ok(report)
    }
}
