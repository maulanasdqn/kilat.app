const MAX_WIDER: usize = 3;
const MAX_WORDS: usize = 6;
const SHORTEST_PART: usize = 3;

pub fn build_wider_words(word: &str) -> Vec<String> {
    let parts: Vec<&str> = word.split_whitespace().collect();
    let count = parts.len();
    let mut wider: Vec<String> = Vec::new();
    for start in 1..count {
        wider.push(parts[start..].join(" "));
    }
    if count > 2 {
        wider.insert(1, parts[..count - 1].join(" "));
    }
    wider.truncate(MAX_WIDER);
    wider
}

pub fn list_search_parts(search: &str) -> Vec<String> {
    let words: Vec<&str> = search.split_whitespace().take(MAX_WORDS).collect();
    let mut parts = Vec::new();
    for size in (1..words.len()).rev() {
        let found = words.windows(size).map(|part| part.join(" "));
        parts.extend(found.filter(|part| part.chars().count() >= SHORTEST_PART));
    }
    parts
}

#[cfg(test)]
#[path = "wider_words_tests.rs"]
mod tests;
