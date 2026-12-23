use super::*;

fn build_request<'a>(source: &'a str, search: &'a str) -> ListRequest<'a> {
    ListRequest {
        base: "/products",
        key: SOURCE_KEY,
        source,
        search,
        page: 2,
        extra: "",
    }
}

#[test]
fn list_path_skips_empty_filters() {
    let path = build_list_path(&build_request(ALL_SOURCES, "  "));
    assert_eq!(path, "/products?page=2&per_page=25");
}

#[test]
fn list_path_encodes_the_search() {
    let path = build_list_path(&build_request("lazada", "serum & toner"));
    assert_eq!(
        path,
        "/products?page=2&per_page=25&source=lazada&q=serum%20%26%20toner"
    );
}

#[test]
fn query_value_encodes_unicode() {
    assert_eq!(encode_query_value("é"), "%C3%A9");
}

#[test]
fn list_path_uses_the_filter_key() {
    let request = ListRequest {
        base: "/shops",
        key: "sort",
        source: "growth",
        search: "",
        page: 1,
        extra: "media=video",
    };
    assert_eq!(
        build_list_path(&request),
        "/shops?page=1&per_page=25&sort=growth&media=video"
    );
}

#[test]
fn list_path_keeps_a_raw_preset() {
    let request = ListRequest {
        base: "/shops",
        key: RAW_KEY,
        source: "sort=ads&tracked=true",
        search: "",
        page: 1,
        extra: "",
    };
    assert_eq!(
        build_list_path(&request),
        "/shops?page=1&per_page=25&sort=ads&tracked=true"
    );
}
