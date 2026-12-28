use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::card_email::EmailReason;
use super::error::DomainError;
use super::left_match::LeftOut;
use super::port::Result;
use super::post_check::{has_unknown_number, list_words};
use super::post_owner::{has_open_fact, has_promise};
use super::post_port::PostFacts;
use super::sentences::split_sentences;

pub const LONGEST_FIRST: usize = 80;
const LONGEST_LATER: usize = 50;
const SHORTEST_LATER: usize = 25;
const LONGEST_SUBJECT: usize = 60;
const SHORTEST_QUOTE: usize = 2;
const LONGEST_QUOTE: usize = 160;
const MOST_REASONS: usize = 3;
const SHORTEST_ADDRESS: usize = 10;
const LONGEST_ADDRESS: usize = 200;
const LANGUAGE: &str = "en";
const LINK_SIGNS: [&str; 4] = ["://", "www.", "@", ".com"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct EmailWords {
    pub subject: String,
    pub text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct EmailDraft {
    pub subject: String,
    pub paragraphs: Vec<String>,
    pub site_quotes: Vec<String>,
    pub brand_facts: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmailRequest {
    pub workspace_id: Option<Uuid>,
    pub company: String,
    pub website: Option<String>,
    pub site_text: String,
    pub facts: PostFacts,
    pub tone: String,
    pub left_out: Vec<String>,
    pub turn: i64,
    pub last_email: Option<EmailWords>,
    pub problems: Vec<String>,
}

fn has_quote(text: &str, quote: &str) -> bool {
    let words = list_words(quote);
    let is_short = quote.chars().count() <= LONGEST_QUOTE && words.len() >= SHORTEST_QUOTE;
    let text = format!(" {} ", list_words(text).join(" "));
    is_short && text.contains(&format!(" {} ", words.join(" ")))
}

pub fn read_postal_address(text: &str) -> Result<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = text.trim_end_matches(['.', ',']).to_string();
    let count = text.chars().count();
    let is_whole = (SHORTEST_ADDRESS..=LONGEST_ADDRESS).contains(&count);
    if is_whole && text.contains(|sign: char| sign.is_ascii_digit()) {
        return Ok(text);
    }
    let text = "Write the whole address, such as 14 Harbor Street, Portland, OR 97201.";
    Err(DomainError::InvalidInput(text.to_string()))
}

#[must_use]
pub fn build_email_end(brand: &str, postal_address: &str) -> String {
    let brand = brand.trim();
    let offer = if brand.is_empty() {
        "This is an offer. Our address is".to_string()
    } else {
        format!("This is an offer from {brand},")
    };
    format!("{offer} {postal_address}. Reply \"no\" and we do not write again")
}

impl EmailDraft {
    pub fn build_words(&self) -> EmailWords {
        let parts = self.paragraphs.iter().map(|part| part.trim());
        let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        EmailWords {
            subject: self.subject.trim().trim_end_matches('.').to_string(),
            text: parts.join("\n\n"),
        }
    }

    #[must_use]
    pub fn build_true(self, request: &EmailRequest) -> Self {
        let mut quotes = self.site_quotes;
        quotes.retain(|quote| has_quote(&request.site_text, quote));
        quotes.truncate(MOST_REASONS);
        let known = request.facts.list_brand_lines();
        let mut facts = self.brand_facts;
        facts.retain(|fact| known.contains(fact));
        facts.truncate(MOST_REASONS);
        Self {
            site_quotes: quotes,
            brand_facts: facts,
            ..self
        }
    }

    pub fn list_reasons(&self, website: Option<&str>) -> Vec<EmailReason> {
        let link = website.map(|website| format!("https://{website}"));
        let quotes = self.site_quotes.iter().map(|quote| EmailReason {
            text: quote.trim().to_string(),
            link: link.clone(),
        });
        let facts = self.brand_facts.iter().map(|fact| EmailReason {
            text: fact.clone(),
            link: None,
        });
        quotes.chain(facts).collect()
    }
}

impl PostFacts {
    fn list_brand_lines(&self) -> Vec<String> {
        let lines = self.facts_of_the_brand.iter().chain(&self.way_to_buy);
        lines.chain([&self.sells]).cloned().collect()
    }
}

impl EmailRequest {
    pub fn get_longest(&self) -> usize {
        let last = self.last_email.as_ref();
        let last = last.map(|words| words.text.split_whitespace().count());
        last.map_or(LONGEST_FIRST, |count| {
            count.saturating_sub(1).clamp(SHORTEST_LATER, LONGEST_LATER)
        })
    }

    #[must_use]
    pub fn build_known(&self, draft: &EmailDraft) -> PostFacts {
        let quotes = draft.site_quotes.join(". ");
        let product_text = format!("The website of {} says: {quotes}", self.company);
        PostFacts {
            product_text,
            ..self.facts.clone()
        }
    }

    fn list_untrue(&self, whole: &str, known: &str) -> Vec<String> {
        let left_out = LeftOut::build(&self.left_out, LANGUAGE).find_in(whole);
        let left_out = left_out
            .iter()
            .map(|word| format!("Do not write \"{word}\""));
        let mut problems: Vec<String> = left_out.collect();
        let is_open = |sentence: &String| {
            has_unknown_number(sentence, known)
                || has_promise(sentence, known)
                || has_open_fact(sentence, known)
        };
        let open = whole.lines().flat_map(split_sentences).filter(is_open);
        problems.extend(open.map(|sentence| format!("No fact shows this: {sentence}")));
        problems
    }

    pub fn list_problems(&self, draft: &EmailDraft) -> Vec<String> {
        let words = draft.build_words();
        let whole = format!("{}\n{}", words.subject, words.text);
        let known = self.build_known(draft).build_text();
        let mut problems = Vec::new();
        let longest = self.get_longest();
        let count = words.text.split_whitespace().count();
        if words.subject.is_empty() || count == 0 {
            problems.push("The subject or the text is empty".to_string());
        }
        if words.subject.chars().count() > LONGEST_SUBJECT {
            problems.push(format!(
                "The subject has more than {LONGEST_SUBJECT} characters"
            ));
        }
        if count > longest {
            problems.push(format!(
                "The text has {count} words. Write {longest} at most"
            ));
        }
        if words.text.matches('?').count() != 1 {
            problems.push("The text must have one question".to_string());
        }
        let brand = self.facts.brand.to_lowercase();
        let plain = whole.to_lowercase().replace(&brand, "");
        if LINK_SIGNS.iter().any(|sign| plain.contains(sign)) {
            problems.push("The email has a link or an address".to_string());
        }
        problems.extend(self.list_untrue(&whole, &known));
        problems
    }
}

#[cfg(test)]
#[path = "email_words_tests.rs"]
mod tests;
