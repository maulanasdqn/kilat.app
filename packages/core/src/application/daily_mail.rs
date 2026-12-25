use chrono::{DateTime, Utc};

use super::post_mail::Letter;
use crate::domain::mail_page::{MailPage, MailPart, MailRow};
use crate::domain::mail_port::Mail;
use crate::domain::post_waiting::WaitingPost;

const MAX_ROWS: usize = 10;
const DAILY_END: &str =
    "You get this email once a day at most, and only when something new needs you";

#[derive(Debug, Clone)]
pub struct BrandPosts {
    pub brand: String,
    pub posts: Vec<WaitingPost>,
}

struct BrandRow<'a> {
    brand: &'a str,
    row: &'a WaitingPost,
}

fn format_count(count: usize) -> String {
    match count {
        1 => "1 post needs you".to_string(),
        count => format!("{count} posts need you"),
    }
}

fn format_rest(count: usize) -> Option<MailPart> {
    let text = match count {
        0 => return None,
        1 => "And 1 more post".to_string(),
        count => format!("And {count} more posts"),
    };
    Some(MailPart::Text(text))
}

fn list_shares(brands: &[&BrandPosts]) -> Vec<usize> {
    let mut left = MAX_ROWS.saturating_sub(brands.len());
    let shares = brands.iter().map(|brand| {
        let more = left.min(brand.posts.len() - 1);
        left -= more;
        more + 1
    });
    shares.collect()
}

fn format_brands(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [name] => (*name).to_string(),
        [first, second] => format!("{first} and {second}"),
        [first, others @ ..] => format!("{first} and {} more brands", others.len()),
    }
}

fn format_subject(rows: &[BrandRow], has_brands: bool) -> Option<String> {
    let (first, others) = rows.split_first()?;
    if has_brands {
        return Some(format_count(rows.len()));
    }
    let name = first.row.post.format_name();
    Some(match others.len() {
        0 => format!("{name} needs you"),
        1 => format!("{name} and 1 more post need you"),
        count => format!("{name} and {count} more posts need you"),
    })
}

impl Letter {
    fn build_brand_row(&self, found: &BrandRow, now: DateTime<Utc>) -> MailRow {
        let row = self.build_row(found.row, now);
        if found.brand.is_empty() {
            return row;
        }
        let text = format!("{}. {}", found.brand, row.text);
        MailRow { text, ..row }
    }

    pub fn build_daily_mail(&self, brands: &[BrandPosts], now: DateTime<Utc>) -> Option<Mail> {
        let mut open: Vec<&BrandPosts> = brands.iter().collect();
        open.retain(|brand| !brand.posts.is_empty());
        let has_brands = open.len() > 1;
        let rows = open.iter().flat_map(|found| {
            let brand = if has_brands { found.brand.as_str() } else { "" };
            found.posts.iter().map(move |row| BrandRow { brand, row })
        });
        let rows: Vec<BrandRow> = rows.collect();
        let subject = format_subject(&rows, has_brands)?;
        let shares = list_shares(&open).into_iter().zip(&open);
        let shown = shares.flat_map(|(share, found)| {
            let brand = if has_brands { found.brand.as_str() } else { "" };
            let rows = found.posts.iter().take(share);
            rows.map(move |row| BrandRow { brand, row })
        });
        let mut shown = shown
            .take(MAX_ROWS)
            .map(|row| self.build_brand_row(&row, now));
        let first = shown.next().map(MailPart::FirstRow);
        let page = MailPage::default()
            .add_part(MailPart::Title(format_count(rows.len())))
            .add_parts(first)
            .add_parts(shown.map(MailPart::Row))
            .add_parts(format_rest(rows.len().saturating_sub(MAX_ROWS)))
            .add_part(MailPart::End(DAILY_END.to_string()));
        let names: Vec<&str> = open.iter().map(|found| found.brand.as_str()).collect();
        let letter = Self {
            brand: format_brands(&names),
            ..self.clone()
        };
        Some(letter.build_mail(&subject, page))
    }
}

#[cfg(test)]
#[path = "daily_mail_tests.rs"]
mod tests;
