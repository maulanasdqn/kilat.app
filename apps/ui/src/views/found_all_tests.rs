use super::*;

#[test]
fn build_path_of_words() {
    let path = build_found_path(" coffee & tea ", "country=US%2CGB");
    let wanted = "/search?q=coffee%20%26%20tea&limit=5&country=US%2CGB";
    assert_eq!(path.as_deref(), Some(wanted));
    assert_eq!(build_found_path("  ", "country=US"), None);
}

#[test]
fn find_shop_by_address() {
    let path = build_found_path("https://www.harbor.example/shop", "");
    assert_eq!(path.as_deref(), Some("/search?q=harbor.example&limit=5"));
}
