use super::*;

fn build_request<'a>(view: &'a str, search: &'a str) -> ListRequest<'a> {
    ListRequest {
        base: "/products",
        view,
        search,
        page: 2,
        extra: "",
    }
}

#[test]
fn build_path_skips_empty() {
    let path = build_list_path(&build_request(&build_source_view(ALL_SOURCES), "  "));
    assert_eq!(path, "/products?page=2&per_page=25");
}

#[test]
fn build_path_encodes_search() {
    let path = build_list_path(&build_request(
        &build_source_view("lazada"),
        "serum & toner",
    ));
    assert_eq!(
        path,
        "/products?page=2&per_page=25&source=lazada&q=serum%20%26%20toner"
    );
}

#[test]
fn encode_query_value_unicode() {
    assert_eq!(encode_query_value("é"), "%C3%A9");
}

#[test]
fn build_path_joins_filters() {
    let request = ListRequest {
        base: "/shops",
        view: &build_sort_view("growth"),
        search: "",
        page: 1,
        extra: "media=video",
    };
    assert_eq!(
        build_list_path(&request),
        "/shops?page=1&per_page=25&sort=growth&media=video"
    );
}
