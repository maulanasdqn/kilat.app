pub fn format_left_line(words: &[String]) -> Option<String> {
    let marked: Vec<String> = words.iter().map(|word| format!("“{word}”")).collect();
    let (last, others) = marked.split_last()?;
    let line = if others.is_empty() {
        format!("This post says {last}. Your brand leaves it out")
    } else {
        let others = others.join(", ");
        format!("This post says {others} and {last}. Your brand leaves them out")
    };
    Some(line)
}

#[cfg(test)]
#[path = "left_line_tests.rs"]
mod tests;
