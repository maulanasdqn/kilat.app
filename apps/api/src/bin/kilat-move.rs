use std::path::PathBuf;
use std::process::ExitCode;

use kilat_api::account_mover::{read_old_total, read_old_workspaces, AccountMover};
use kilat_api::file_mover::FileMover;
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealMoveRepository, SurrealStore};

const FILES: &str = "files";

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    let folder = folder.ok_or_else(|| anyhow::anyhow!("Add the folder of the export."))?;
    let old = read_old_workspaces(&folder)?;
    let total = read_old_total(&folder)?;
    let store = SurrealStore::connect(&SurrealConfig::from_env()?).await?;
    let files = FileMover::new(folder.join(FILES), build_media_store()?);
    let mover = AccountMover::new(SurrealMoveRepository::new(store), files);
    let report = mover.move_workspaces(&old, total).await?;
    println!("{}", report.format_lines());
    Ok(if report.is_equal() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
