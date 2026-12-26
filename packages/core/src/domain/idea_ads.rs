use chrono::{DateTime, Duration, Utc};

use super::brand_index::format_name_key;
use super::brand_profile::format_short_text;
use super::idea_sources::LONGEST_LINE;
use super::left_match::LeftOut;
use super::marketing::Ad;
use super::sentences::split_sentences;
use super::week_idea::{IdeaReason, IdeaSources, WeekIdea, REST_DAYS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdOrigin {
    Saved,
    Followed,
    Market,
}

#[derive(Debug, Clone)]
pub struct IdeaAd {
    pub ad: Ad,
    pub origin: AdOrigin,
}

impl IdeaAd {
    pub fn is_open(&self, left_out: LeftOut) -> bool {
        let details = &self.ad.details;
        let body = details.body.as_deref().unwrap_or_default();
        !left_out.is_in(&format!("{}\n{body}", details.title))
    }

    fn find_brand_key(&self) -> String {
        format_name_key(self.ad.details.brand.as_deref().unwrap_or_default())
    }

    fn build_idea(&self) -> WeekIdea {
        let reason = IdeaReason::Ad {
            brand: self.ad.details.brand.clone(),
            days: self.ad.days_running,
            line: find_ad_line(&self.ad),
            is_saved: self.origin == AdOrigin::Saved,
            is_market: self.origin == AdOrigin::Market,
        };
        WeekIdea {
            ad_id: Some(self.ad.id),
            ..WeekIdea::build(format!("ad:{}", self.ad.id), reason)
        }
    }
}

pub fn find_ad_line(ad: &Ad) -> String {
    let (title, body) = (&ad.details.title, ad.details.body.as_deref());
    let brand = ad.details.brand.as_deref().unwrap_or_default();
    let is_name = [format!("{brand} on Google"), format!("{brand} ad")].contains(title);
    let body = body.filter(|body| is_name && !body.trim().is_empty());
    let text = body.unwrap_or(title);
    let sentences = split_sentences(text);
    let first = sentences.first().map(String::as_str).unwrap_or_default();
    format_short_text(first.trim_end_matches('.'), LONGEST_LINE)
}

fn sort_by_brand<'a>(rows: &[&'a IdeaAd]) -> Vec<&'a IdeaAd> {
    let keys: Vec<(AdOrigin, String)> = rows
        .iter()
        .map(|row| (row.origin, row.find_brand_key()))
        .collect();
    let find_turn = |place: usize| {
        let known = keys.iter().take(place);
        known.filter(|key| **key == keys[place]).count()
    };
    let mut turns: Vec<(AdOrigin, usize, &'a IdeaAd)> = rows
        .iter()
        .enumerate()
        .map(|(place, row)| (row.origin, find_turn(place), *row))
        .collect();
    turns.sort_by_key(|(origin, turn, _)| (*origin, *turn));
    turns.into_iter().map(|(_, _, row)| row).collect()
}

impl IdeaSources {
    pub(super) fn list_ad_ideas(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let since = now - Duration::days(REST_DAYS);
        let find_last = |row: &IdeaAd| {
            let used = self.list_used();
            let own = used.filter(|post| post.ad_id == Some(row.ad.id));
            own.map(|post| post.created_at).max()
        };
        let rows = self.ads.iter().map(|row| (find_last(row), row));
        let open = rows.filter(|(last, _)| last.is_none_or(|last| last <= since));
        let (old, new): (Vec<_>, Vec<_>) = open.partition(|(last, _)| last.is_some());
        let list = |rows: Vec<(Option<DateTime<Utc>>, &IdeaAd)>| {
            let ads: Vec<&IdeaAd> = rows.into_iter().map(|row| row.1).collect();
            let ideas = sort_by_brand(&ads).into_iter().map(IdeaAd::build_idea);
            ideas.collect::<Vec<_>>()
        };
        [list(new), list(old)].concat()
    }
}

#[cfg(test)]
#[path = "idea_ads_tests.rs"]
mod tests;
