use unicode_normalization::UnicodeNormalization;

const FIRST_MARK: char = '\u{300}';
const LAST_MARK: char = '\u{36f}';

fn is_mark(letter: char) -> bool {
    (FIRST_MARK..=LAST_MARK).contains(&letter)
}

fn find_plain_letters(letter: char) -> Option<&'static str> {
    match letter {
        'ß' => Some("ss"),
        'æ' => Some("ae"),
        'œ' => Some("oe"),
        'ø' => Some("o"),
        'ł' => Some("l"),
        'đ' | 'ð' => Some("d"),
        'þ' => Some("th"),
        'ı' => Some("i"),
        _ => None,
    }
}

fn find_long_vowel(letter: char) -> Option<&'static str> {
    match letter {
        'ä' => Some("ae"),
        'ö' | 'ø' => Some("oe"),
        'ü' => Some("ue"),
        'å' => Some("aa"),
        _ => None,
    }
}

fn fold_lowered(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for letter in text.nfd().filter(|letter| !is_mark(*letter)) {
        match find_plain_letters(letter) {
            Some(plain) => folded.push_str(plain),
            None => folded.push(letter),
        }
    }
    folded
}

pub fn fold_text(text: &str) -> String {
    fold_lowered(&text.to_lowercase())
}

fn fold_long_vowels(text: &str) -> Option<String> {
    let lowered: String = text.to_lowercase().nfc().collect();
    if !lowered.contains(|letter| find_long_vowel(letter).is_some()) {
        return None;
    }
    let mut written = String::with_capacity(lowered.len());
    for letter in lowered.chars() {
        match find_long_vowel(letter) {
            Some(vowel) => written.push_str(vowel),
            None => written.push(letter),
        }
    }
    Some(fold_lowered(&written))
}

pub fn build_search_text(texts: &[Option<&str>]) -> String {
    let mut lines = Vec::new();
    for text in texts.iter().flatten().filter(|text| !text.is_empty()) {
        lines.push(fold_text(text));
        lines.extend(fold_long_vowels(text));
    }
    lines.join("\n")
}

#[cfg(test)]
#[path = "text_fold_tests.rs"]
mod tests;
