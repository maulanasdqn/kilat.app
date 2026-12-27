use crate::api::result_types::ResultNumbers;
use crate::api::result_types::ResultRow;
use crate::api::result_types::ResultSum;
use crate::clock::format_clock;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;

pub const UNKNOWN: &str = "Not known";
pub const EARLY: &str = "Too early to compare";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsualLevel {
    Times(i64),
    Over(i64),
    More,
    Same,
    Less,
    Half,
    FarLess,
}

impl UsualLevel {
    pub fn compare(count: i64, usual: i64) -> Self {
        let is_over = |parts: i64| count * 100 >= usual * parts;
        match usual {
            _ if count == usual => Self::Same,
            0 => Self::More,
            _ if is_over(180) => Self::count_times(count, usual),
            _ if is_over(120) => Self::More,
            _ if is_over(85) => Self::Same,
            _ if is_over(60) => Self::Less,
            _ if is_over(40) => Self::Half,
            _ => Self::FarLess,
        }
    }

    fn count_times(count: i64, usual: i64) -> Self {
        let times = (count * 2 + usual) / (usual * 2);
        let is_near = (count - times * usual).abs() * 10 <= times * usual;
        if is_near {
            Self::Times(times)
        } else {
            Self::Over(count / usual)
        }
    }

    pub fn is_good(self) -> bool {
        matches!(self, Self::Times(_) | Self::Over(_) | Self::More)
    }

    pub fn format_line(self) -> String {
        let line = match self {
            Self::Times(2) => "twice your usual",
            Self::Over(2) => "more than twice your usual",
            Self::Times(times) => return format!("{} times your usual", format_count(times)),
            Self::Over(times) => {
                return format!("more than {} times your usual", format_count(times))
            }
            Self::More => "more than usual",
            Self::Same => "about your usual",
            Self::Less => "less than usual",
            Self::Half => "half your usual",
            Self::FarLess => "far less than usual",
        };
        line.to_string()
    }

    pub fn format_cell(self) -> String {
        let line = self.format_line();
        let (first, rest) = line.split_at(1);
        format!("{}{rest}", first.to_uppercase())
    }

    pub fn format_title(self) -> String {
        let title = match self {
            Self::Times(2) => "Twice your usual views",
            Self::Over(2) => "More than twice your usual views",
            Self::Times(times) => return format!("{} times your usual views", format_count(times)),
            Self::Over(times) => {
                return format!("More than {} times your usual views", format_count(times))
            }
            Self::More => "More views than usual",
            Self::Same => "About your usual views",
            Self::Less => "Fewer views than usual",
            Self::Half => "Half your usual views",
            Self::FarLess => "Far fewer views than usual",
        };
        title.to_string()
    }
}

pub fn find_level(row: &ResultRow) -> Option<UsualLevel> {
    let views = row.numbers?.views;
    Some(UsualLevel::compare(views, row.usual.views?))
}

pub fn format_known(count: Option<i64>) -> String {
    count.map_or_else(|| UNKNOWN.to_string(), format_count)
}

pub fn join_words(words: &[String], last: &str) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., end] => format!("{} {last} {end}", first.join(", ")),
    }
}

fn list_kinds(numbers: &ResultNumbers) -> [(&'static str, Option<i64>); 3] {
    [
        ("like", numbers.likes),
        ("comment", numbers.comments),
        ("share", numbers.shares),
    ]
}

pub fn format_views(row: &ResultRow, numbers: &ResultNumbers) -> String {
    let views = format_noun_count(numbers.views, "view");
    let level = find_level(row).map(UsualLevel::format_line);
    let level = level.unwrap_or_else(|| EARLY.to_lowercase());
    format!("{views}, {level}")
}

pub fn has_number(row: &ResultRow, (name, count): (&str, Option<i64>)) -> bool {
    let has_name = matches!(name, "Views" | "Comments" | "comment");
    !row.is_article || has_name || count.is_some()
}

pub fn format_reactions(row: &ResultRow, numbers: &ResultNumbers) -> String {
    let mut kinds = list_kinds(numbers).to_vec();
    kinds.retain(|kind| has_number(row, *kind));
    let known = kinds.iter().filter_map(|(noun, count)| {
        let count = (*count)?;
        Some(format_noun_count(count, noun))
    });
    let known: Vec<String> = known.collect();
    let unknown = kinds.iter().filter(|(_, count)| count.is_none());
    let unknown: Vec<String> = unknown.map(|(noun, _)| format!("{noun}s")).collect();
    let mut parts = vec![known.join(", ")];
    if !unknown.is_empty() {
        let text = join_words(&unknown, "and");
        let (first, rest) = text.split_at(1);
        parts.push(format!("{}{rest} not known", first.to_uppercase()));
    }
    parts.retain(|part| !part.is_empty());
    parts.join(". ")
}

pub fn format_place_day(row: &ResultRow) -> String {
    let start = if row.is_carousel { "Carousel, " } else { "" };
    format!("{start}{}, {}", row.place.get_name(), row.day)
}

pub fn format_no_numbers(row: &ResultRow) -> String {
    match (row.is_article, row.is_today) {
        (true, _) => "Your article is live".to_string(),
        (false, true) => "Posted today. First numbers tomorrow".to_string(),
        (false, false) => format!("kilat cannot read {} yet", row.place.get_name()),
    }
}

pub fn format_rate(row: &ResultRow) -> Option<String> {
    let (numbers, rate) = (row.numbers?, row.rate?);
    let kinds = list_kinds(&numbers);
    let known = kinds.iter().filter(|(_, count)| count.is_some());
    let words: Vec<String> = known.map(|(noun, _)| format!("a {noun}")).collect();
    let words = join_words(&words, "or");
    let sum: i64 = kinds.iter().filter_map(|(_, count)| *count).sum();
    let start = match (sum, rate) {
        (0, _) => format!("No view gave {words}"),
        (_, 0) => format!("Fewer than 1 of every 100 views gave {words}"),
        (_, rate) => format!("{rate} of every 100 views gave {words}"),
    };
    let usual = row.usual.rate;
    let usual = usual.map(|usual| format!(". Your usual is {usual}"));
    Some(format!("{start}{}", usual.unwrap_or_default()))
}

pub fn format_sum_line(sum: &ResultSum) -> String {
    match (sum.count, sum.change) {
        (None, _) => "Add the numbers of a post".to_string(),
        (_, Some(0)) => "Same as before".to_string(),
        (_, Some(change)) if change > 0 => format!("{} more", format_count(change)),
        (_, Some(change)) => format!("{} fewer", format_count(change.abs())),
        (_, None) => format!("From {}", format_noun_count(sum.post_count, "post")),
    }
}

pub fn format_saved(row: &ResultRow) -> Option<String> {
    let time = row.saved_time.as_ref()?;
    let clock = format_clock(&time.time);
    let day = match time.day.as_str() {
        "today" | "yesterday" => time.day.clone(),
        day => format!("on {day}"),
    };
    Some(format!("You added these numbers {day} at {clock}"))
}

#[cfg(test)]
#[path = "result_words_tests.rs"]
mod tests;
