use super::*;

#[test]
fn show_brand_list() {
    let path = "/products?page=1";
    assert_eq!(add_brand_view(path, " "), "/products?page=1&for_brand=true");
    assert_eq!(add_brand_view(path, "mug"), path);
}
