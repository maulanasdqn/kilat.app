use super::*;

fn build_names(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn read_type_from_address() {
    let one = ShopType::One("Hair care".into());
    assert_eq!(ShopType::read(""), ShopType::Brand);
    assert_eq!(ShopType::read("sells=all"), ShopType::All);
    assert_eq!(ShopType::read("sells=Hair%20care"), one);
    assert_eq!(ShopType::read("niche=Hair%20care"), one);
    assert_eq!(one.build_extra(), "sells=Hair%20care");
}

#[test]
fn build_view_with_words() {
    assert_eq!(ShopType::Brand.build_view(" "), "for_brand=true");
    assert_eq!(ShopType::Brand.build_view("mill"), "");
    assert_eq!(ShopType::All.build_view(""), "");
    let one = ShopType::One("Tea".into());
    assert_eq!(one.build_view("mill"), "sells=Tea");
}

#[test]
fn format_title_of_types() {
    let types = build_names(&["Coffee beans", "Tea"]);
    let title = |choice: ShopType, search: &str| choice.format_title(search, &types);
    assert_eq!(
        title(ShopType::Brand, ""),
        "Shops that sell coffee beans and tea"
    );
    assert_eq!(title(ShopType::Brand, "mill"), "Shops with “mill”");
    assert_eq!(title(ShopType::All, ""), "All shops");
    assert_eq!(
        title(ShopType::One("Snacks".into()), ""),
        "Shops that sell snacks"
    );
    assert_eq!(ShopType::Brand.format_title("", &[]), "All shops");
    let many = build_names(&["Tea", "Snacks", "Drinks"]);
    let title = ShopType::Brand.format_title("", &many);
    assert_eq!(title, "Shops that sell what you sell");
}

#[test]
fn list_own_types_first() {
    let rows = list_types(&build_names(&["Tea"]), build_names(&["Snacks", "Tea"]));
    let labels: Vec<&str> = rows.iter().map(|(_, label)| label.as_str()).collect();
    assert_eq!(labels, ["What you sell", "All shops", "Tea", "Snacks"]);
}
