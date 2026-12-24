use super::*;

#[test]
fn show_only_open_features() {
    let early = find_landing_words(false);
    let all = format!("{} {} {}", early.title, early.detail, early.limits);
    assert!(!all.to_lowercase().contains("post"));
    assert!(find_landing_words(true).title.contains("Post your own"));
}
