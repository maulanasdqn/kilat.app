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
fn like_pattern_escapes_wildcards() {
    let pattern = build_filter(Some("50%_off")).like_pattern();
    assert_eq!(pattern.as_deref(), Some("%50\\%\\_off%"));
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
