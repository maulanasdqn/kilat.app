use super::*;

#[test]
fn find_shop_in_address() {
    let build = |shop: &str| ShopAddress::Website(shop.to_string());
    assert_eq!(read_shop_address("yourshop.com"), build("yourshop.com"));
    let long = " https://www.YourShop.co.uk/products?id=1 ";
    assert_eq!(read_shop_address(long), build("yourshop.co.uk"));
    assert_eq!(read_shop_address("notfb.com"), build("notfb.com"));
    assert_eq!(read_shop_address("  "), ShopAddress::Empty);
    for text in ["my shop", "yourshop", ".com", "Call 0800.123 now", "a.b"] {
        assert_eq!(read_shop_address(text), ShopAddress::Unknown, "{text}");
    }
    let long = format!("{}.com", "a".repeat(90));
    assert_eq!(read_shop_address(&long), ShopAddress::Unknown);
}

#[test]
fn find_social_pages() {
    for text in [
        "instagram.com/northbeam",
        "https://www.tiktok.com/@northbeam",
        "m.facebook.com/northbeam",
    ] {
        assert_eq!(read_shop_address(text), ShopAddress::Social, "{text}");
    }
}
