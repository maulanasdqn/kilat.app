use crate::api::project_types::CardPriority;
use crate::api::project_types::PartColor;
use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::api::project_types::StatusType;
use crate::views::dates::format_days_ago;
use crate::views::format::format_price;

const STATUSES: &str = include_str!("../../../../../packages/core/src/domain/project_statuses.tsv");
const SHORT_SIZE: usize = 3;
const LONGEST_VALUE: usize = 10;

pub const PRIORITIES: [CardPriority; 5] = [
    CardPriority::Urgent,
    CardPriority::High,
    CardPriority::Medium,
    CardPriority::Low,
    CardPriority::None,
];

pub const COLORS: [PartColor; 5] = [
    PartColor::Blue,
    PartColor::Purple,
    PartColor::Yellow,
    PartColor::Red,
    PartColor::Green,
];

pub struct CardWords {
    pub add: &'static str,
    pub title: &'static str,
    pub delete: &'static str,
    pub one: &'static str,
    pub more: &'static str,
}

pub fn get_card_words(template: ProjectTemplate) -> &'static CardWords {
    match template {
        ProjectTemplate::Sales => &CardWords {
            add: "Add a company",
            title: "Company name",
            delete: "Delete this company",
            one: "company",
            more: "companies",
        },
        ProjectTemplate::Development => &CardWords {
            add: "Add an issue",
            title: "Title",
            delete: "Delete this issue",
            one: "issue",
            more: "issues",
        },
    }
}

pub fn get_template_words(template: ProjectTemplate) -> (&'static str, &'static str) {
    match template {
        ProjectTemplate::Sales => (
            "Sales",
            "Follow each company from the first email to the deal",
        ),
        ProjectTemplate::Development => (
            "Development",
            "Plan the work of your team and see who does what",
        ),
    }
}

pub fn format_template_statuses(template: ProjectTemplate) -> String {
    let (name, _) = get_template_words(template);
    let key = name.to_lowercase();
    let rows = STATUSES.lines().filter_map(|row| {
        let mut parts = row.split('\t');
        (parts.next()? == key).then(|| parts.next())?
    });
    rows.collect::<Vec<_>>().join(", ")
}

pub fn format_priority(priority: CardPriority) -> &'static str {
    match priority {
        CardPriority::Urgent => "Urgent",
        CardPriority::High => "High",
        CardPriority::Medium => "Medium",
        CardPriority::Low => "Low",
        CardPriority::None => "None",
    }
}

pub fn get_priority_look(priority: CardPriority) -> &'static str {
    match priority {
        CardPriority::Urgent => "font-semibold text-destructive",
        CardPriority::High => "font-semibold text-brand",
        _ => "text-foreground/85",
    }
}

pub fn get_color_words(color: PartColor) -> (&'static str, &'static str) {
    match color {
        PartColor::Gray => ("Gray", "bg-[#8a8a8a]"),
        PartColor::Blue => ("Blue", "bg-[#7ba6e0]"),
        PartColor::Purple => ("Purple", "bg-[#c890e0]"),
        PartColor::Yellow => ("Yellow", "bg-[#f2c230]"),
        PartColor::Red => ("Red", "bg-[#e08570]"),
        PartColor::Green => ("Green", "bg-[#6fc08f]"),
        PartColor::Dark => ("Dark gray", "bg-[#5c5c5c]"),
    }
}

pub fn format_number(project: &Project, card: &ProjectCard) -> String {
    format!("{}-{}", project.short_name, card.number)
}

pub fn format_value(value: i64, currency: &str) -> String {
    let price = format_price(Some(value), currency);
    price.replacen(".00", "", 1)
}

pub fn format_card_count(template: ProjectTemplate, count: usize) -> String {
    let words = get_card_words(template);
    let name = if count == 1 { words.one } else { words.more };
    format!("{count} {name}")
}

pub fn format_small_count(count: usize) -> String {
    match count {
        5 => "five".to_string(),
        6 => "six".to_string(),
        _ => count.to_string(),
    }
}

pub fn format_open_sum(
    template: ProjectTemplate,
    (count, value): (usize, i64),
    currency: &str,
) -> String {
    let words = format_card_count(template, count).replacen(' ', " open ", 1);
    if value == 0 {
        return words;
    }
    format!("{words}, {}", format_value(value, currency))
}

pub fn format_shown_sum(
    template: ProjectTemplate,
    (shown, value, all): (usize, i64, usize),
    currency: &str,
) -> String {
    let words = format!("{shown} of {}", format_card_count(template, all));
    if value == 0 {
        return words;
    }
    format!("{words}, {}", format_value(value, currency))
}

fn find_moved_day(project: &Project, card: &ProjectCard) -> Option<String> {
    let status = project.find_status(&card.status_id)?;
    let has_day = status.status_type != StatusType::Waiting;
    format_days_ago(&card.moved_at).filter(|_| has_day)
}

pub fn format_card_line(project: &Project, card: &ProjectCard) -> String {
    let value = card
        .value
        .map(|value| format_value(value, &project.currency));
    match (value, find_moved_day(project, card)) {
        (Some(value), Some(day)) => format!("{value}, moved {day}"),
        (None, Some(day)) => format!("Moved {day}"),
        (value, None) => value.unwrap_or_default(),
    }
}

pub fn format_phone_line(project: &Project, card: &ProjectCard) -> String {
    let number = format_number(project, card);
    match find_moved_day(project, card) {
        Some(day) => format!("{number}, moved {day}"),
        None => number,
    }
}

pub fn build_short_name(name: &str) -> String {
    let signs = name.chars().filter(char::is_ascii_alphanumeric);
    signs.take(SHORT_SIZE).collect::<String>().to_uppercase()
}

pub fn parse_value(text: &str) -> Result<Option<i64>, String> {
    let is_wanted = |sign: &char| !sign.is_whitespace() && !"$€£".contains(*sign);
    let text: String = text.chars().filter(is_wanted).collect();
    if text.is_empty() {
        return Ok(None);
    }
    let cut = text.rfind(['.', ',']).filter(|cut| text.len() - cut <= 3);
    let (whole, cents) = cut.map_or((text.as_str(), ""), |cut| (&text[..cut], &text[cut + 1..]));
    let whole = whole.replace(['.', ','], "");
    let number = format!("{whole}{cents:0<2}");
    let is_number = number.chars().all(|sign| sign.is_ascii_digit());
    let value = number.parse::<i64>().ok();
    let value = value.filter(|_| is_number && !whole.is_empty() && whole.len() <= LONGEST_VALUE);
    let error = "Write a number, such as 3,600";
    value.map(Some).ok_or_else(|| error.to_string())
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
