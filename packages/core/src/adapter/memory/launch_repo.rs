use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{lock, MemoryAccountRepository};
use crate::domain::launch::{LaunchRepository, LaunchSource, LaunchTurn, LaunchVisitor};
use crate::domain::port::Result;

pub struct LaunchRow {
    visitor: LaunchVisitor,
    taken_at: Option<DateTime<Utc>>,
    tries: u32,
}

#[async_trait]
impl LaunchRepository for MemoryAccountRepository {
    async fn save_launch_visitor(&self, visitor: &LaunchVisitor) -> Result<()> {
        let mut rows = lock(&self.launches);
        rows.retain(|row| row.visitor.key != visitor.key || row.visitor.email == visitor.email);
        if rows.iter().all(|row| row.visitor.email != visitor.email) {
            rows.push(LaunchRow {
                visitor: visitor.clone(),
                taken_at: None,
                tries: 0,
            });
        }
        Ok(())
    }

    async fn list_launch_sources(&self) -> Result<Vec<LaunchSource>> {
        let mut counts: BTreeMap<Option<String>, usize> = BTreeMap::new();
        for row in lock(&self.launches).iter() {
            *counts.entry(row.visitor.source.clone()).or_default() += 1;
        }
        let rows = counts.into_iter();
        let mut rows: Vec<LaunchSource> = rows
            .map(|(source, count)| LaunchSource { source, count })
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.count));
        Ok(rows)
    }

    async fn take_launch_emails(&self, turn: LaunchTurn) -> Result<Vec<String>> {
        let accounts = lock(&self.accounts);
        let has_account = |email: &str| accounts.iter().any(|row| row.person.email == email);
        let is_free = |row: &LaunchRow| row.taken_at.is_none_or(|taken| taken <= turn.retry_before);
        let mut rows = lock(&self.launches);
        rows.retain(|row| !(is_free(row) && row.tries >= turn.max_tries));
        rows.retain(|row| !has_account(&row.visitor.email));
        let mut found = Vec::new();
        for row in rows.iter_mut().filter(|row| is_free(row)).take(turn.size) {
            row.taken_at = Some(turn.now);
            row.tries += 1;
            found.push(row.visitor.email.clone());
        }
        Ok(found)
    }

    async fn delete_launch_visitor(&self, email: &str) -> Result<()> {
        lock(&self.launches).retain(|row| row.visitor.email != email);
        Ok(())
    }
}
