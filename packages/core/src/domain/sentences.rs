const SENTENCE_ENDS: [char; 4] = ['.', '!', '?', '\u{2026}'];
const SHORT_FORMS: &str = include_str!("short_forms.tsv");
const LONGEST_DAY: usize = 2;
const LONGEST_PIECE: usize = 2;
const OPEN_SIGNS: [char; 8] = [
    '(', '[', '"', '\'', '\u{201c}', '\u{201e}', '\u{ab}', '\u{bf}',
];

fn has_digit_start(text: &str) -> bool {
    text.starts_with(|sign: char| sign.is_ascii_digit())
}

fn is_short_form(word: &str, last: &str) -> bool {
    let word = word.trim_start_matches(OPEN_SIGNS).to_lowercase();
    let Some(word) = word.strip_suffix('.') else {
        return false;
    };
    let is_day = word.len() <= LONGEST_DAY && word.chars().all(|sign| sign.is_ascii_digit());
    let mut pieces = word.split('.');
    let has_short_pieces = pieces.all(|piece| {
        let size = piece.chars().count();
        size > 0 && size <= LONGEST_PIECE && piece.chars().all(char::is_alphabetic)
    });
    let is_letter = word.chars().count() == 1 && !has_digit_start(last);
    let is_letters = has_short_pieces && (is_letter || word.contains('.'));
    let mut forms = SHORT_FORMS
        .lines()
        .flat_map(|line| line.split('\t').skip(1));
    is_day || is_letters || forms.any(|form| form == word)
}

fn has_small_start(text: &str) -> bool {
    let text = text.trim_start_matches(OPEN_SIGNS);
    text.chars().next().is_some_and(char::is_lowercase)
}

fn split_line(line: &str) -> Vec<String> {
    let is_small_text = has_small_start(line);
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut last = "";
    let mut words = line.split_whitespace().peekable();
    while let Some(word) = words.next() {
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        let next = words.peek();
        let is_open = next.is_some_and(|next| {
            is_short_form(word, last) || !is_small_text && has_small_start(next)
        });
        if word.ends_with(SENTENCE_ENDS) && !is_open {
            sentences.push(std::mem::take(&mut current));
        }
        last = word;
    }
    if !current.is_empty() {
        sentences.push(current);
    }
    sentences
}

pub fn split_sentences(text: &str) -> Vec<String> {
    text.lines().flat_map(split_line).collect()
}

#[cfg(test)]
#[path = "sentences_tests.rs"]
mod tests;
