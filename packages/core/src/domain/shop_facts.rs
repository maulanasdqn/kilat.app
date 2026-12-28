use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::shop_figures::AdSpan;

const NEW_DAYS: i64 = 7;
const NOTE_START: &str = "What kilat knows: ";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RecentAds {
    pub live_count: i64,
    pub new_count: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShopFacts {
    pub ads: RecentAds,
    pub product_count: i64,
    pub launch_count: i64,
}

fn count_spans(spans: &[AdSpan], is_match: impl Fn(&AdSpan) -> bool) -> i64 {
    let count = spans.iter().filter(|span| is_match(span)).count();
    i64::try_from(count).unwrap_or(i64::MAX)
}

#[must_use]
pub fn count_recent_ads(
    spans: &[AdSpan],
    (since, now): (Option<DateTime<Utc>>, DateTime<Utc>),
) -> RecentAds {
    let start = now - Duration::days(NEW_DAYS);
    let is_live = |span: &AdSpan| span.last_seen_at > start;
    let can_compare = since.is_some_and(|since| since < start);
    RecentAds {
        live_count: count_spans(spans, is_live),
        new_count: count_spans(spans, |span| {
            can_compare && is_live(span) && span.start_order > start
        }),
    }
}

fn format_count(count: i64, name: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {name}{ending}")
}

fn format_new(count: i64, days: &str) -> String {
    match count {
        0 => String::new(),
        1 => format!(", and 1 of them is new {days}"),
        _ => format!(", and {count} of them are new {days}"),
    }
}

impl ShopFacts {
    #[must_use]
    pub fn list_lines(&self) -> Vec<String> {
        let ads = format_count(self.ads.live_count, "ad");
        let new_ads = format_new(self.ads.new_count, "this week");
        let products = format_count(self.product_count, "product");
        let launches = format_new(
            self.launch_count.min(self.product_count),
            "in the last 30 days",
        );
        let lines = [
            (self.ads.live_count, format!("They have {ads} now{new_ads}")),
            (
                self.product_count,
                format!("They sell {products}{launches}"),
            ),
        ];
        let known = lines.into_iter().filter(|(count, _)| *count > 0);
        known.map(|(_, line)| line).collect()
    }

    #[must_use]
    pub fn build_note(&self) -> Option<String> {
        let lines = self.list_lines();
        (!lines.is_empty()).then(|| format!("{NOTE_START}{}", lines.join(". ")))
    }
}

#[cfg(test)]
#[path = "shop_facts_tests.rs"]
mod tests;
