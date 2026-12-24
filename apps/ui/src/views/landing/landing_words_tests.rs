use super::*;

#[test]
fn find_shop_in_address() {
    let find = |address| find_shop_name(address);
    assert_eq!(find("yourshop.com"), Some("yourshop.com".to_string()));
    let long = " https://www.YourShop.co.uk/products?id=1 ";
    assert_eq!(find(long), Some("yourshop.co.uk".to_string()));
    for text in [
        "",
        "my shop",
        "yourshop",
        ".com",
        "Call 0800.123 now",
        "a.b",
    ] {
        assert_eq!(find(text), None, "{text}");
    }
    assert_eq!(find(&format!("{}.com", "a".repeat(90))), None);
}

#[test]
fn show_only_open_features() {
    let early = find_landing_words(false);
    let all = format!("{} {} {}", early.title, early.detail, early.limits);
    assert!(!all.to_lowercase().contains("post"));
    assert!(find_landing_words(true).title.contains("Post your own"));
}
