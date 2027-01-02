use crate::api::ad_types::Ad;
use crate::api::look_types::SearchState;
use crate::api::look_types::SourceLook;
use crate::api::look_types::WordLook;
use crate::views::ad_words::find_ad_brand;
use crate::views::ad_words::format_first_found;
use crate::views::ad_words::is_seen_live;
use crate::views::country_words::format_countries;
use crate::views::country_words::join_codes;
use crate::views::format::format_noun_count;

const LOOK_MILLIS: u32 = 4_000;
const WAIT_MILLIS: u32 = 30_000;

pub fn format_source_name(source: &str) -> &'static str {
    match source {
        "google_ads" => "Google",
        _ => "Facebook and Instagram",
    }
}

impl WordLook {
    pub fn join_codes(&self) -> String {
        join_codes(&self.countries)
    }

    fn find_state(&self, state: SearchState) -> Option<&SourceLook> {
        self.sources.iter().find(|look| look.state == state)
    }

    pub fn is_running(&self) -> bool {
        self.find_state(SearchState::Running).is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.ad_count == 0
            && self
                .sources
                .iter()
                .all(|look| look.state == SearchState::Empty)
    }

    pub fn find_pause(&self) -> Option<u32> {
        if self.is_running() {
            return Some(LOOK_MILLIS);
        }
        self.find_state(SearchState::Waiting).map(|_| WAIT_MILLIS)
    }

    pub fn format_title(&self) -> String {
        let word = &self.word;
        if self.is_running() {
            return format!("Looking for {word} ads");
        }
        if let Some(look) = self.find_state(SearchState::Waiting) {
            return format!("{} did not open", format_source_name(&look.source));
        }
        if let Some(look) = self.find_state(SearchState::Failed) {
            return format!("{} did not open today", format_source_name(&look.source));
        }
        if self.is_empty() {
            return format!("No ads for {word}");
        }
        if self.ad_count == 0 && self.find_state(SearchState::Closed).is_some() {
            return format!("No new ads for {word} now");
        }
        format!("{} for {word}", format_noun_count(self.ad_count, "ad"))
    }

    pub fn format_detail(&self) -> String {
        if self.is_running() {
            return "You can close kilat. We keep looking and save what we find".to_string();
        }
        if self.find_state(SearchState::Waiting).is_some() {
            return "We try again soon. You do not need to do anything".to_string();
        }
        if let Some(look) = self.find_state(SearchState::Failed) {
            let text = if look.has_next_day {
                "We look again tomorrow. You do not need to do anything"
            } else {
                "Look for it again tomorrow"
            };
            return text.to_string();
        }
        if let Some(look) = self.find_state(SearchState::Closed) {
            let name = format_source_name(&look.source);
            let next = if self.ad_count > 0 {
                "You see the ads that kilat has"
            } else {
                "Look again later"
            };
            return format!("We cannot look on {name} now. {next}");
        }
        let names: Vec<&str> = self
            .sources
            .iter()
            .map(|look| format_source_name(&look.source))
            .collect();
        let names = match names.as_slice() {
            [_, _] => "Facebook, Instagram and Google".to_string(),
            names => names.join(" "),
        };
        let places = format_countries(&self.countries);
        format!("We looked on {names} in {places} today")
    }

    pub fn format_short_state(&self) -> String {
        if self.ad_count > 0 {
            return format_noun_count(self.ad_count, "ad");
        }
        if self.is_running() {
            return "Looking".to_string();
        }
        if self.is_empty() {
            return "No ads".to_string();
        }
        if self.find_state(SearchState::Closed).is_some() {
            return "Not now".to_string();
        }
        "Did not open".to_string()
    }
}

pub fn format_source_state(look: &SourceLook, next_time: Option<&str>) -> String {
    if look.ad_count > 0 && look.state != SearchState::Waiting {
        return format_noun_count(look.ad_count, "ad");
    }
    match look.state {
        SearchState::Running => "Looking".to_string(),
        SearchState::Waiting => next_time.map_or_else(
            || "Again soon".to_string(),
            |time| format!("Again at {time}"),
        ),
        SearchState::Failed if look.has_next_day => "Again tomorrow".to_string(),
        SearchState::Failed => "Did not open".to_string(),
        SearchState::Closed => "Not now".to_string(),
        SearchState::Found | SearchState::Empty => "No ads".to_string(),
    }
}

pub fn format_run(ad: &Ad) -> String {
    let brand = find_ad_brand(ad);
    let verb = if is_seen_live(ad) {
        "runs for"
    } else {
        "ran for"
    };
    ad.days_running.map_or_else(
        || format!("{brand}. {}", format_first_found(ad.days_since_found)),
        |days| format!("{brand}, {verb} {}", format_noun_count(days, "day")),
    )
}

pub fn format_first_letter(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + letters.as_str()
    })
}

#[cfg(test)]
#[path = "look_words_tests.rs"]
mod tests;
