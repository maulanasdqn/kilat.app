use super::post::Post;

const LONGEST_NAME: usize = 80;
const NEGATIVE_WORDS: [&str; 7] = ["not", "never", "no", "nicht", "kein", "pas", "non"];
const LINE_ENDS: [char; 5] = [',', '.', ':', ';', ' '];

fn is_negative(word: &str) -> bool {
    let word = word.trim_end_matches(LINE_ENDS).to_lowercase();
    NEGATIVE_WORDS.contains(&word.as_str())
}

fn format_short_name(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let text = words.join(" ");
    if text.chars().count() <= LONGEST_NAME {
        return text.trim_end_matches('.').to_string();
    }
    let start: String = text.chars().take(LONGEST_NAME).collect();
    let mut end = start.rfind(' ').unwrap_or(start.len());
    let next = text[end..].split_whitespace().next().unwrap_or_default();
    if is_negative(next) {
        end = start[..end].rfind(' ').unwrap_or(end);
    }
    format!("{}…", start[..end].trim_end_matches(LINE_ENDS))
}

impl Post {
    pub fn format_name(&self) -> String {
        let line = &self.words.first_line;
        let line = if line.is_empty() {
            &self.product.title
        } else {
            line
        };
        format!("“{}”", format_short_name(line))
    }
}

#[cfg(test)]
#[path = "post_name_tests.rs"]
mod tests;
