use super::*;

fn build_filter(search: Option<&str>) -> ListFilter {
    ListFilter {
        source: Some("lazada".to_string()),
        search: search.map(String::from),
        page: 3,
        per_page: 25,
    }
}

#[test]
fn get_offset_skips_pages() {
    assert_eq!(build_filter(None).offset(), 50);
}

#[test]
fn get_offset_page_zero() {
    let filter = ListFilter {
        page: 0,
        ..build_filter(None)
    };
    assert_eq!(filter.offset(), 0);
}

#[test]
fn match_source_by_filter() {
    let filter = build_filter(None);
    assert!(filter.is_source_match("lazada"));
    assert!(!filter.is_source_match("tokopedia"));
}

#[test]
fn match_text_ignores_case() {
    let filter = build_filter(Some("SERUM"));
    assert!(filter.is_text_match(&[None, Some("Vitamin C serum")]));
    assert!(!filter.is_text_match(&[Some("Toner")]));
}

#[test]
fn match_text_any_order() {
    let filter = build_filter(Some("roast  harbor"));
    assert!(filter.is_text_match(&[Some("Harbor Coffee"), Some("A dark roast")]));
    assert!(!filter.is_text_match(&[Some("Harbor Coffee"), None]));
}

#[test]
fn build_words_with_limit() {
    let filter = build_filter(Some("a b c d e f g h i j"));
    assert_eq!(filter.get_search_words().len(), 8);
}

#[test]
fn match_start_of_niche() {
    let niches = ["Steak knives".to_string(), "Café goods".to_string()];
    for (text, is_found) in [
        ("cafe", true),
        ("knives steak", true),
        ("kni", true),
        ("tea", false),
        ("cafe steak", false),
        (" ", false),
    ] {
        let found = build_filter(Some(text)).is_niche_match(&niches);
        assert_eq!(found, is_found, "{text}");
    }
}
