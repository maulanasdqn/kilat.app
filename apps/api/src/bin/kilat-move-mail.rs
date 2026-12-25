use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context;
use chrono::NaiveDate;
use kilat_api::account_mover::read_old_workspaces;
use kilat_api::file_mover::FileMover;
use kilat_api::move_sender::{MoveSender, SendMode};
use kilat_api::work_maker::WorkMaker;
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::smtp_mail::SmtpMailer;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealMoveRepository, SurrealStore};
use kilat_core::application::move_mail::MoveMailKind;

const FILES: &str = "files";
const HELP: &str = "Write: kilat-move-mail <folder of the export> <day as 2027-01-18, or moved> \
    [send]";

fn read_env(name: &str) -> anyhow::Result<String> {
    let value = std::env::var(name).unwrap_or_default();
    anyhow::ensure!(!value.trim().is_empty(), "Set {name}.");
    Ok(value)
}

fn read_kind(text: &str) -> anyhow::Result<MoveMailKind> {
    if text == "moved" {
        return Ok(MoveMailKind::Moved);
    }
    let day = text.parse::<NaiveDate>().context(HELP)?;
    anyhow::ensure!(
        day > chrono::Utc::now().date_naive(),
        "The day {day} is not in the future."
    );
    Ok(MoveMailKind::Before(day))
}

fn read_mode(text: Option<&str>) -> anyhow::Result<SendMode> {
    match text {
        None => Ok(SendMode::Count),
        Some("send") => Ok(SendMode::Send),
        Some(_) => anyhow::bail!(HELP),
    }
}

async fn build_sender(folder: PathBuf, kind: MoveMailKind) -> anyhow::Result<MoveSender> {
    let sender = read_env("MOVE_MAIL_FROM")?;
    let mailer = SmtpMailer::build(&read_env("SMTP_URL")?, &sender)?;
    let mailer = mailer.use_reply_address(&read_env("SUPPORT_EMAIL")?)?;
    let store = SurrealStore::connect(&SurrealConfig::from_env()?).await?;
    let media = build_media_store()?;
    Ok(MoveSender {
        moves: SurrealMoveRepository::new(store),
        mailer: Arc::new(mailer),
        work: WorkMaker {
            files: FileMover::new(folder.join(FILES), media.clone()),
            media,
            site_url: read_env("SITE_URL")?,
        },
        kind,
    })
}

#[tokio::main]
async fn main() -> anyhow::Result<ExitCode> {
    tracing_subscriber::fmt().init();
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut words = words.iter().map(String::as_str);
    let folder = PathBuf::from(words.next().context(HELP)?);
    let kind = read_kind(words.next().context(HELP)?)?;
    let mode = read_mode(words.next())?;
    let old = read_old_workspaces(&folder)?;
    let report = build_sender(folder, kind)
        .await?
        .send_mails(&old, mode)
        .await?;
    println!("People who move: {}", report.people);
    if mode == SendMode::Count {
        println!("No email went out. Add the word send at the end to send them.");
        return Ok(ExitCode::SUCCESS);
    }
    println!("Sent now: {}", report.sent);
    println!("Sent before: {}", report.sent_before);
    println!(
        "No email, the address is not confirmed: {}",
        report.not_confirmed
    );
    println!("Failed: {}", report.failed.len());
    Ok(if report.failed.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
