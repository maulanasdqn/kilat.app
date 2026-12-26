use super::*;

#[test]
fn read_plain_sources() {
    let read = |text: &str| read_launch_source(text);
    assert_eq!(read(" Google ").as_deref(), Some("google"));
    assert_eq!(read("news_letter-1").as_deref(), Some("news_letter-1"));
    assert_eq!(read("<b>x</b>").as_deref(), Some("bxb"));
    assert_eq!(read(&"a".repeat(90)).map(|text| text.len()), Some(60));
    assert_eq!(read(" \n"), None);
}

#[test]
fn read_first_language() {
    let read = |text: &str| read_browser_language(text);
    assert_eq!(read("de-DE,de;q=0.9,en;q=0.8").as_deref(), Some("de-de"));
    assert_eq!(read("en").as_deref(), Some("en"));
    for header in ["", "*", "a language with spaces", "abcdefghijklmnop"] {
        assert_eq!(read(header), None, "{header}");
    }
}
