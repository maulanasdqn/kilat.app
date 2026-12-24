use super::*;

fn list_values(choices: &Choices) -> Vec<&str> {
    choices.iter().map(|(value, _)| value.as_str()).collect()
}

#[test]
fn choice_reads_what_it_writes() {
    let extra = "sort=price_high&launched_within_days=30&currency=USD";
    let choice = ProductChoice::read("shopify", extra);
    assert_eq!(choice.build_extra(), extra);
    assert_eq!(choice.find_title(), "Highest price, in USD");
    let plain = ProductChoice::read(ALL_SOURCES, "");
    assert_eq!(plain.build_extra(), "sort=sold");
    assert_eq!(plain.find_title(), "Most sold in total");
}

#[test]
fn price_sort_needs_one_currency() {
    let codes = ["USD".to_string(), "IDR".to_string()];
    let mut choice = ProductChoice::read(ALL_SOURCES, "");
    assert_eq!(
        list_values(&list_sorts(&choice, &codes)),
        ["sold", "newest"]
    );
    assert_eq!(list_sorts(&choice, &codes[..1]).len(), SORTS.len());
    choice.set_currency("IDR".into());
    assert_eq!(list_sorts(&choice, &codes).len(), SORTS.len());
    choice.pick_sort("price_low".into(), &codes);
    assert_eq!(choice.build_extra(), "sort=price_low&currency=IDR");
}

#[test]
fn new_source_drops_the_currency() {
    let mut choice = ProductChoice::read("shopify", "sort=price_low&currency=USD");
    choice.set_source("tokopedia".into());
    assert_eq!(choice.build_extra(), "sort=sold");
}
