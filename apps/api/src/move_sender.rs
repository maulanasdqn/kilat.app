use std::collections::HashMap;
use std::sync::Arc;

use chrono::Utc;
use kilat_core::adapter::surreal::SurrealMoveRepository;
use kilat_core::application::account_move::{build_moved, build_person_id};
use kilat_core::application::move_mail::{BillLine, LoginWay, MoveLetter, MoveMailKind};
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::billing::BillingStatus;
use kilat_core::domain::mail_port::Mailer;
use kilat_core::domain::move_sheet::MoveSheetRepository;
use kilat_core::domain::old_account::{MoveNumbers, MoveResult, OldPerson, OldWorkspace};
use uuid::Uuid;

use crate::work_maker::WorkMaker;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendMode {
    Count,
    Send,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SendReport {
    pub people: usize,
    pub sent: usize,
    pub sent_before: usize,
    pub not_confirmed: usize,
    pub failed: Vec<Uuid>,
}

pub struct MoveSender {
    pub moves: SurrealMoveRepository,
    pub mailer: Arc<dyn Mailer>,
    pub work: WorkMaker,
    pub kind: MoveMailKind,
}

struct Team<'a> {
    old: &'a OldWorkspace,
    numbers: MoveNumbers,
}

type TeamCounts = HashMap<String, usize>;

fn has_bill(old: &OldWorkspace, person: &OldPerson) -> bool {
    let paid = old.subscription.as_ref().filter(|paid| !paid.is_ending);
    let is_paid = paid.is_some_and(|paid| paid.status == BillingStatus::Active);
    is_paid && person.role == MemberRole::Owner
}

fn find_login_way(person: &OldPerson) -> LoginWay {
    if person.has_second_step {
        return LoginWay::SecondStep;
    }
    if person.find_password().is_some() {
        return LoginWay::SamePassword;
    }
    LoginWay::NewPassword
}

fn count_teams(teams: &[Team]) -> TeamCounts {
    let mut counts = TeamCounts::new();
    for person in teams.iter().flat_map(|team| team.old.list_open_people()) {
        *counts.entry(person.id.clone()).or_default() += 1;
    }
    counts
}

impl Team<'_> {
    fn find_shown_numbers(&self) -> MoveNumbers {
        let credits = self.old.credits.as_ref();
        if credits.is_some_and(|credits| credits.is_old_trial(Utc::now())) {
            return MoveNumbers {
                credits: 0,
                ..self.numbers
            };
        }
        self.numbers
    }

    fn build_letter<'a>(
        &'a self,
        person: &'a OldPerson,
        (site_url, work_link, counts): (&'a str, Option<&'a str>, &TeamCounts),
    ) -> MoveLetter<'a> {
        let has_teams = counts.get(&person.id).is_some_and(|count| *count > 1);
        let brand = self.old.brand.as_ref().map(|brand| brand.name.as_str());
        MoveLetter {
            to: &person.email,
            site_url,
            work_link,
            team: brand.filter(|name| has_teams && !name.is_empty()),
            numbers: self.find_shown_numbers(),
            own_channels: self.old.waiting.own_channels,
            archived_drafts: self.old.archive.len() as i64,
            bill: if has_bill(self.old, person) {
                BillLine::Same
            } else {
                BillLine::Nothing
            },
            login: find_login_way(person),
        }
    }
}

impl MoveSender {
    async fn find_numbers(&self, old: &OldWorkspace) -> anyhow::Result<Option<MoveNumbers>> {
        if old.is_closed() || !old.list_wait_reasons().is_empty() {
            return Ok(None);
        }
        if self.kind == MoveMailKind::Moved {
            let sheet = self.moves.find_sheet(old.id).await?;
            return Ok(sheet.and_then(|sheet| sheet.after));
        }
        let Some(moved) = build_moved(old) else {
            return Ok(None);
        };
        let can_move = self.moves.find_result(&moved).await? == MoveResult::Moved;
        Ok(can_move.then(|| old.count_numbers()))
    }

    async fn take_people<'a>(
        &self,
        team: &'a Team<'_>,
        report: &mut SendReport,
    ) -> anyhow::Result<Vec<(&'a OldPerson, Uuid)>> {
        let mut taken = Vec::new();
        for person in team.old.list_open_people() {
            let id = build_person_id(&person.id);
            if !person.is_confirmed {
                report.not_confirmed += 1;
            } else if self
                .moves
                .try_take_mail((team.old.id, id), self.kind.get_key())
                .await?
            {
                taken.push((person, id));
            } else {
                report.sent_before += 1;
            }
        }
        Ok(taken)
    }

    async fn send_team(
        &self,
        (team, counts): (&Team<'_>, &TeamCounts),
        report: &mut SendReport,
    ) -> anyhow::Result<()> {
        let people = self.take_people(team, report).await?;
        if people.is_empty() {
            return Ok(());
        }
        let link = self.work.save_work(team.old).await;
        for (person, id) in people {
            let sent = match &link {
                Ok(link) => {
                    let parts = (self.work.site_url.as_str(), link.as_deref(), counts);
                    let mail = team.build_letter(person, parts).build_mail(self.kind);
                    self.mailer
                        .send_mail(&mail)
                        .await
                        .map_err(|error| error.to_string())
                }
                Err(error) => Err(error.to_string()),
            };
            if let Err(error) = sent {
                tracing::error!(%id, %error, "An email about the move did not go out.");
                let ids = (team.old.id, id);
                self.moves.delete_mail(ids, self.kind.get_key()).await?;
                report.failed.push(id);
            } else {
                report.sent += 1;
            }
        }
        Ok(())
    }

    pub async fn send_mails(
        &self,
        old: &[OldWorkspace],
        mode: SendMode,
    ) -> anyhow::Result<SendReport> {
        let mut teams = Vec::new();
        for workspace in old {
            if let Some(numbers) = self.find_numbers(workspace).await? {
                teams.push(Team {
                    old: workspace,
                    numbers,
                });
            }
        }
        let counts = count_teams(&teams);
        let mut report = SendReport {
            people: counts.len(),
            ..SendReport::default()
        };
        if mode == SendMode::Send {
            for team in &teams {
                self.send_team((team, &counts), &mut report).await?;
            }
        }
        Ok(report)
    }
}
