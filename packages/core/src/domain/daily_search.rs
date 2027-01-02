use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;

use super::brand_profile::BrandProfile;
use super::buyer_question::QuestionTopic;
use super::country::{INDONESIA, INDONESIA_SOURCES};
use super::search_words::list_brand_words;
use super::source_search::{SearchTopic, META_SOURCE};
use super::source_switch::SourceSwitch;

const LOOK_HOURS: i64 = 12;
const MOST_TOPICS: usize = 4;
const SLEEP_DAYS: i64 = 14;
const VISIT_MINUTES: i64 = 60;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct WatchedBrand {
    pub countries: Vec<String>,
    pub product_types: Vec<String>,
    pub own_words: Vec<String>,
    pub language: Option<String>,
    pub follows: Vec<String>,
    #[serde(skip)]
    pub topics: Vec<SearchTopic>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DailyPart {
    pub topics: Vec<SearchTopic>,
    pub left: usize,
}

fn build_ad_topic(word: &str, country: &str) -> SearchTopic {
    SearchTopic::build(META_SOURCE, word, Some(country))
}

impl WatchedBrand {
    pub fn build(profile: &BrandProfile, follows: Vec<String>) -> Self {
        Self {
            countries: profile.countries.clone(),
            product_types: profile.details.product_types.clone(),
            own_words: profile.details.own_words.clone(),
            language: profile.details.language.clone(),
            follows,
            topics: Vec::new(),
        }
    }

    fn list_words(&self, product_type: &str, country: &str) -> Vec<String> {
        let language = self.language.as_deref().unwrap_or_default();
        list_brand_words(product_type, country, (language, &self.own_words))
    }

    pub fn list_product_topics(&self) -> Vec<SearchTopic> {
        let mut topics = Vec::new();
        for word in &self.product_types {
            for country in &self.countries {
                topics.extend(
                    self.list_words(word, country)
                        .iter()
                        .map(|word| build_ad_topic(word, country)),
                );
            }
            if self.countries.iter().any(|code| code == INDONESIA) {
                let build = |source| SearchTopic::build(source, word, None);
                topics.extend(INDONESIA_SOURCES.map(build));
            }
        }
        topics
    }

    fn list_main_words(&self) -> Vec<(String, String)> {
        let pairs = self.product_types.iter().flat_map(|product_type| {
            let countries = self.countries.iter();
            countries.map(move |country| (product_type, country))
        });
        let words = pairs.filter_map(|(product_type, country)| {
            let word = self.list_words(product_type, country).into_iter().next()?;
            Some((word, country.clone()))
        });
        words.collect()
    }

    pub fn list_question_topics(&self) -> Vec<QuestionTopic> {
        let words = self.list_main_words().into_iter();
        let mut known = HashSet::new();
        let topics = words
            .map(|(word, country)| QuestionTopic { word, country })
            .filter(|topic| known.insert(topic.clone()));
        topics.take(MOST_TOPICS).collect()
    }

    pub fn list_first_topics(&self) -> Vec<SearchTopic> {
        let first = Self {
            countries: self.countries.iter().take(1).cloned().collect(),
            product_types: self.product_types.iter().take(1).cloned().collect(),
            follows: Vec::new(),
            ..self.clone()
        };
        let mut topics = first.list_product_topics();
        topics.retain(|topic| topic.source == META_SOURCE);
        topics
    }

    pub fn list_follow_topics(&self) -> Vec<SearchTopic> {
        let names = self.follows.iter();
        names.flat_map(|name| self.list_name_topics(name)).collect()
    }

    pub fn list_name_topics(&self, name: &str) -> Vec<SearchTopic> {
        let countries = self.countries.iter();
        countries
            .map(|country| SearchTopic::build_for_name(name, country))
            .collect()
    }
}

pub fn build_daily_part(
    brands: &[WatchedBrand],
    (done, switch): (Vec<SearchTopic>, &SourceSwitch),
    limit: usize,
) -> DailyPart {
    let mut known: HashSet<SearchTopic> = done.into_iter().collect();
    let mut topics: Vec<SearchTopic> = Vec::new();
    for brand in brands {
        let mut wanted = brand.list_follow_topics();
        wanted.extend(brand.list_product_topics());
        wanted.extend(brand.topics.iter().cloned());
        for topic in wanted {
            let is_open = topic.is_valid() && switch.is_open(&topic.source);
            if is_open && known.insert(topic.clone()) {
                topics.push(topic);
            }
        }
    }
    let left = topics.len().saturating_sub(limit);
    topics.truncate(limit);
    DailyPart { topics, left }
}

pub fn find_look_start(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::hours(LOOK_HOURS)
}

pub fn find_awake_start(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::days(SLEEP_DAYS)
}

impl BrandProfile {
    pub fn is_new_visit(&self, now: DateTime<Utc>) -> bool {
        let pause = Duration::minutes(VISIT_MINUTES);
        self.opened_at.is_none_or(|opened| now - opened >= pause)
    }

    pub fn is_back(&self, now: DateTime<Utc>) -> bool {
        let awake = find_awake_start(now);
        self.opened_at.is_some_and(|opened| opened < awake)
    }
}

#[cfg(test)]
#[path = "daily_search_tests.rs"]
mod tests;
