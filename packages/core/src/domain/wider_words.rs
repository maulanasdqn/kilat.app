const MAX_WIDER: usize = 3;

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

#[cfg(test)]
#[path = "wider_words_tests.rs"]
mod tests;
