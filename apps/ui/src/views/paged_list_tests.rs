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
fn list_path_skips_empty_filters() {
    let path = build_list_path(&build_request(&build_source_view(ALL_SOURCES), "  "));
    assert_eq!(path, "/products?page=2&per_page=25");
}

#[test]
fn list_path_encodes_the_search() {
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
fn query_value_encodes_unicode() {
    assert_eq!(encode_query_value("é"), "%C3%A9");
}

#[test]
fn list_path_joins_the_view_and_the_filters() {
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
