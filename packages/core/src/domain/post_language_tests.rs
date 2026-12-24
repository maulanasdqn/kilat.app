use super::*;

fn find(countries: &[&str], language: Option<&str>) -> &'static str {
    let countries: Vec<String> = countries.iter().map(ToString::to_string).collect();
    find_post_language(&countries, language)
}

#[test]
fn find_language_of_buyers() {
    assert_eq!(find(&["DE", "US"], Some("en")), "German");
    assert_eq!(find(&["US"], Some("de")), "English");
    assert_eq!(find(&["BE"], Some("fr")), "French");
    assert_eq!(find(&["BE"], Some("en")), "Dutch");
    assert_eq!(find(&["GR"], None), "English");
    assert_eq!(find(&[], Some("it")), "Italian");
    assert_eq!(find(&[], None), "English");
}
