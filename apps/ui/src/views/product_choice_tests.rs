use super::*;

fn list_values(choices: &Choices) -> Vec<&str> {
    choices.iter().map(|(value, _)| value.as_str()).collect()
}

#[test]
fn read_choice_from_address() {
    let extra = "sort=price_high&launched_within_days=30&currency=USD";
    let choice = ProductChoice::read("shopify", extra, true);
    assert_eq!(choice.build_extra(), extra);
    assert_eq!(choice.find_title(), "Highest price, in USD");
    let plain = ProductChoice::read(ALL_SOURCES, "", true);
    assert_eq!(plain.build_extra(), "sort=sold");
    assert_eq!(plain.find_title(), "Most sold in total");
}

#[test]
fn sort_price_needs_currency() {
    let codes = ["USD".to_string(), "IDR".to_string()];
    let mut choice = ProductChoice::read(ALL_SOURCES, "", true);
    assert_eq!(
        list_values(&list_sorts(&choice, &codes)),
        ["sold", "climbing", "place", "newest"]
    );
    assert_eq!(list_sorts(&choice, &codes[..1]).len(), SORTS.len());
    choice.set_currency("IDR".into());
    assert_eq!(list_sorts(&choice, &codes).len(), SORTS.len());
    choice.set_sort("price_low".into(), &codes);
    assert_eq!(choice.build_extra(), "sort=price_low&currency=IDR");
}

#[test]
fn set_source_drops_currency() {
    let mut choice = ProductChoice::read("shopify", "sort=price_low&currency=USD", true);
    choice.set_source("tokopedia".into());
    assert_eq!(choice.build_extra(), "sort=sold");
}

#[test]
fn hide_sales_without_source() {
    let choice = ProductChoice::read(ALL_SOURCES, "", false);
    assert_eq!(choice.build_extra(), "sort=climbing");
    assert_eq!(
        list_values(&list_sorts(&choice, &[])),
        ["climbing", "place", "newest"]
    );
    let old_link = ProductChoice::read(ALL_SOURCES, "sort=sold", false);
    assert_eq!(old_link.sort, "climbing");
    let mut picked = ProductChoice::read(ALL_SOURCES, "", true);
    picked.set_source("shopify".into());
    assert_eq!(picked.sort, "climbing");
    picked.set_source("lazada".into());
    assert_eq!(picked.sort, "sold");
}
