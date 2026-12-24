use super::*;

#[test]
fn write_query_each_part() {
    let text = "view=meta_ads&q=roast%20harbor&page=3&sort=newest&media=video";
    let query = ListQuery::from(text);
    assert_eq!(query.view, "meta_ads");
    assert_eq!(query.search, "roast harbor");
    assert_eq!(query.page, Some(3));
    assert_eq!(query.extra, "sort=newest&media=video");
    assert_eq!(query.to_string(), text);
}

#[test]
fn write_empty_query() {
    assert_eq!(ListQuery::from(""), ListQuery::default());
    assert_eq!(ListQuery::default().to_string(), "");
}

#[test]
fn parse_query_drops_unknown() {
    let query = ListQuery::from("per_page=9000&page=x&q=100%");
    assert_eq!(query.search, "100%");
    assert_eq!(query.page, None);
    assert_eq!(query.extra, "");
}

#[test]
fn decode_plus_and_unicode() {
    assert_eq!(decode_query_value("caf%C3%A9+noir"), "café noir");
    assert_eq!(decode_query_value("é%zz"), "é%zz");
}

#[test]
fn find_extra_by_key() {
    let extra = "sort=newest&niche=Skin%20Care";
    assert_eq!(
        find_extra_value(extra, "niche").as_deref(),
        Some("Skin Care")
    );
    assert_eq!(find_extra_value(extra, "media"), None);
}
