use super::article::{ArticlePart, ArticleWords, MAX_PARTS};
use super::html_tags::remove_html_tags;

const LIST_SIGNS: [&str; 5] = ["- ", "* ", "+ ", "\u{2022} ", "> "];
const RULE_SIGNS: [char; 4] = ['-', '*', '_', '='];
const SHORTEST_RULE: usize = 3;

#[derive(Debug, PartialEq, Eq)]
enum TextLine {
    Empty,
    Heading(String),
    Item(String),
    Plain(String),
}

fn remove_stars(word: &str) -> String {
    if word == "*" {
        return word.to_string();
    }
    let letters: Vec<char> = word.chars().collect();
    let is_letter = |place: Option<usize>| {
        let letter = place.and_then(|place| letters.get(place));
        letter.is_some_and(|letter| letter.is_alphanumeric())
    };
    let is_open = |place: usize| is_letter(place.checked_sub(1)) && is_letter(Some(place + 1));
    let shown = letters.iter().enumerate();
    let shown = shown.filter(|(place, letter)| **letter != '*' || is_open(*place));
    shown.map(|(_, letter)| *letter).collect()
}

fn remove_inline_signs(text: &str) -> String {
    let text = text.replace("**", "").replace("__", "").replace('`', "");
    let words = text.split(' ').map(remove_stars);
    words.collect::<Vec<String>>().join(" ").trim().to_string()
}

fn is_rule(line: &str) -> bool {
    let is_long = line.chars().count() >= SHORTEST_RULE;
    let mut signs = RULE_SIGNS.iter();
    is_long && signs.any(|sign| line.chars().all(|letter| letter == *sign))
}

fn read_line(line: &str) -> TextLine {
    let line = line.trim();
    if line.is_empty() || is_rule(line) {
        return TextLine::Empty;
    }
    let heading = line.trim_start_matches('#');
    if heading.len() < line.len() && heading.starts_with(' ') {
        return TextLine::Heading(remove_inline_signs(heading.trim_end_matches('#')));
    }
    let item = LIST_SIGNS.iter().find_map(|sign| line.strip_prefix(sign));
    match item {
        Some(item) => TextLine::Item(remove_inline_signs(item)),
        None => TextLine::Plain(remove_inline_signs(line)),
    }
}

fn read_short_text(text: &str) -> String {
    let text = remove_html_tags(text);
    let line = text.lines().find(|line| !line.trim().is_empty());
    match read_line(line.unwrap_or_default()) {
        TextLine::Empty => String::new(),
        TextLine::Heading(text) | TextLine::Item(text) | TextLine::Plain(text) => text,
    }
}

impl ArticlePart {
    fn is_empty(&self) -> bool {
        self.heading.is_empty() && self.text.is_empty()
    }

    fn add_text(&mut self, (space, text): (&str, &str)) {
        if !self.text.is_empty() {
            self.text.push_str(space);
        }
        self.text.push_str(text);
    }

    fn split_headings(&self, (title, room): (&str, usize)) -> Vec<Self> {
        let mut parts = vec![Self {
            heading: read_short_text(&self.heading),
            text: String::new(),
        }];
        for line in remove_html_tags(&self.text).lines() {
            let count = parts.len();
            let Some(part) = parts.last_mut() else {
                continue;
            };
            match read_line(line) {
                TextLine::Empty => part.add_text(("\n\n", "")),
                TextLine::Heading(heading) if heading == title => {}
                TextLine::Heading(heading) if part.is_empty() => part.heading = heading,
                TextLine::Heading(heading) if count <= room => parts.push(Self {
                    heading,
                    text: String::new(),
                }),
                TextLine::Heading(text) | TextLine::Item(text) => part.add_text(("\n\n", &text)),
                TextLine::Plain(text) => part.add_text(("\n", &text)),
            }
        }
        parts
    }
}

impl ArticleWords {
    #[must_use]
    pub fn remove_code_signs(&self) -> Self {
        let title = read_short_text(&self.title);
        let mut room = MAX_PARTS.saturating_sub(self.parts.len());
        let mut parts = Vec::new();
        for part in &self.parts {
            let found = part.split_headings((&title, room));
            room = room.saturating_sub(found.len() - 1);
            parts.extend(found);
        }
        Self { title, parts }
    }
}

#[cfg(test)]
#[path = "code_signs_tests.rs"]
mod tests;
