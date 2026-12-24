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
fn offset_skips_earlier_pages() {
    assert_eq!(build_filter(None).offset(), 50);
}

#[test]
fn offset_treats_page_zero_as_first() {
    let filter = ListFilter {
        page: 0,
        ..build_filter(None)
    };
    assert_eq!(filter.offset(), 0);
}

#[test]
fn source_match_obeys_filter() {
    let filter = build_filter(None);
    assert!(filter.is_source_match("lazada"));
    assert!(!filter.is_source_match("tokopedia"));
}

#[test]
fn text_match_ignores_case() {
    let filter = build_filter(Some("SERUM"));
    assert!(filter.is_text_match(&[None, Some("Vitamin C serum")]));
    assert!(!filter.is_text_match(&[Some("Toner")]));
}

#[test]
fn text_match_finds_words_in_any_order() {
    let filter = build_filter(Some("roast  harbor"));
    assert!(filter.is_text_match(&[Some("Harbor Coffee"), Some("A dark roast")]));
    assert!(!filter.is_text_match(&[Some("Harbor Coffee"), None]));
}

#[test]
fn search_words_have_a_limit() {
    let filter = build_filter(Some("a b c d e f g h i j"));
    assert_eq!(filter.get_search_words().len(), 8);
}
