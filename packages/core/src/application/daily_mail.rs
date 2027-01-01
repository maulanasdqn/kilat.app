use chrono::{DateTime, Utc};

use super::post_mail::Letter;
use crate::domain::due_card::DueCard;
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

fn format_cards(count: usize) -> String {
    match count {
        1 => "1 card".to_string(),
        count => format!("{count} cards"),
    }
}

fn format_title(posts: usize, cards: usize) -> String {
    match (posts, cards) {
        (_, 0) => format_count(posts),
        (0, 1) => "1 card needs you today".to_string(),
        (0, _) => format!("{} need you today", format_cards(cards)),
        (1, _) => format!("1 post and {} need you", format_cards(cards)),
        _ => format!("{posts} posts and {} need you", format_cards(cards)),
    }
}

fn format_card_subject(cards: &[DueCard]) -> Option<String> {
    let (first, others) = cards.split_first()?;
    let title = &first.card.fields.title;
    Some(match others.len() {
        0 => format!("{title} needs you today"),
        1 => format!("{title} and 1 more card need you today"),
        count => format!("{title} and {count} more cards need you today"),
    })
}

fn format_full_subject(
    (rows, cards): (&[BrandRow], &[DueCard]),
    has_brands: bool,
) -> Option<String> {
    match (rows.len(), cards.len()) {
        (_, 0) => format_subject(rows, has_brands),
        (0, _) => format_card_subject(cards),
        (posts, count) => Some(format_title(posts, count)),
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

fn list_open_brands(brands: &[BrandPosts]) -> Vec<&BrandPosts> {
    let open = brands.iter();
    open.filter(|found| !found.posts.is_empty()).collect()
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

    fn build_shown_rows(
        &self,
        (open, has_brands): (&[&BrandPosts], bool),
        now: DateTime<Utc>,
    ) -> Vec<MailRow> {
        let shares = list_shares(open).into_iter().zip(open);
        let shown = shares.flat_map(|(share, found)| {
            let brand = if has_brands { found.brand.as_str() } else { "" };
            let rows = found.posts.iter().take(share);
            rows.map(move |row| BrandRow { brand, row })
        });
        let shown = shown.take(MAX_ROWS);
        shown.map(|row| self.build_brand_row(&row, now)).collect()
    }

    pub fn build_need_parts(
        &self,
        (brands, cards): (&[BrandPosts], &[DueCard]),
        now: DateTime<Utc>,
    ) -> Vec<MailPart> {
        let open = list_open_brands(brands);
        let count: usize = open.iter().map(|found| found.posts.len()).sum();
        if count + cards.len() == 0 {
            return Vec::new();
        }
        let has_brands = open.iter().any(|found| found.brand != self.brand);
        let shown = self.build_shown_rows((&open, has_brands), now);
        let page = MailPage::default()
            .add_part(MailPart::Heading(format_title(count, cards.len())))
            .add_parts(shown.into_iter().map(MailPart::Row))
            .add_parts(format_rest(count.saturating_sub(MAX_ROWS)))
            .add_parts(self.build_due_parts(cards, false));
        page.parts
    }

    pub fn build_daily_mail(
        &self,
        (brands, cards): (&[BrandPosts], &[DueCard]),
        now: DateTime<Utc>,
    ) -> Option<Mail> {
        let open = list_open_brands(brands);
        let has_brands = open.len() > 1;
        let rows = open.iter().flat_map(|found| {
            let brand = if has_brands { found.brand.as_str() } else { "" };
            found.posts.iter().map(move |row| BrandRow { brand, row })
        });
        let rows: Vec<BrandRow> = rows.collect();
        let subject = format_full_subject((&rows, cards), has_brands)?;
        let shown = self.build_shown_rows((&open, has_brands), now);
        let mut shown = shown.into_iter();
        let first = shown.next().map(MailPart::FirstRow);
        let page = MailPage::default()
            .add_part(MailPart::Title(format_title(rows.len(), cards.len())))
            .add_parts(first)
            .add_parts(shown.map(MailPart::Row))
            .add_parts(format_rest(rows.len().saturating_sub(MAX_ROWS)))
            .add_parts(self.build_due_parts(cards, rows.is_empty()))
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
