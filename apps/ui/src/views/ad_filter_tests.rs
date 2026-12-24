use super::*;

#[test]
fn choice_reads_what_it_writes() {
    let extra = "sort=newest&media=video&min_days=60&brand=Harbor%20Roast";
    let choice = AdChoice::read("meta_ads", extra);
    assert_eq!(choice.brand.as_deref(), Some("Harbor Roast"));
    assert_eq!(choice.build_extra(), extra);
}

#[test]
fn clear_keeps_the_brand() {
    let choice = AdChoice::read("meta_ads", "sort=newest&min_days=0&brand=Glow");
    let clear = choice.build_clear();
    assert_eq!(clear.source, ALL_SOURCES);
    assert_eq!(
        clear.build_extra(),
        "sort=running&media=all&min_days=30&brand=Glow"
    );
}

#[test]
fn product_stays_in_the_address() {
    let extra = "sort=running&media=all&min_days=0&product=p1";
    let choice = AdChoice::read(ALL_SOURCES, extra);
    assert_eq!(choice.build_extra(), extra);
    assert_eq!(choice.build_clear().product.as_deref(), Some("p1"));
}

#[test]
fn count_path_holds_the_search() {
    let choice = AdChoice::read("meta_ads", "");
    assert_eq!(
        choice.build_count_path(" old beans "),
        "/ads?per_page=1&q=old%20beans&source=meta_ads&sort=running&media=all&min_days=0"
    );
}

#[test]
fn ads_of_one_brand_have_no_country_limit() {
    assert!(is_market_wide("sort=running&min_days=30"));
    assert!(!is_market_wide("sort=running&brand=Glow"));
    assert!(!is_market_wide("sort=running&product=p1"));
}
