use super::*;

#[test]
fn read_choice_from_address() {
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
fn build_address_with_product() {
    let extra = "sort=running&media=all&min_days=0&product=p1";
    let choice = AdChoice::read(ALL_SOURCES, extra);
    assert_eq!(choice.build_extra(), extra);
    assert_eq!(choice.build_clear().product.as_deref(), Some("p1"));
}

#[test]
fn build_count_with_search() {
    let choice = AdChoice::read("meta_ads", "");
    assert_eq!(
        choice.build_count_path(" old beans "),
        "/ads?per_page=1&q=old%20beans&source=meta_ads&sort=running&media=all&min_days=0"
    );
}

#[test]
fn build_brand_ads_worldwide() {
    assert!(is_market_wide("sort=running&min_days=30"));
    assert!(!is_market_wide("sort=running&brand=Glow"));
    assert!(!is_market_wide("sort=running&product=p1"));
    assert!(!is_market_wide("sort=running&country=US"));
}

#[test]
fn build_all_ads_choice() {
    let choice = AdChoice::read(
        "google_ads",
        "sort=newest&media=image&min_days=30&brand=Glow",
    );
    assert!(choice.is_narrow());
    let all = choice.build_all();
    assert_eq!(all.source, ALL_SOURCES);
    assert_eq!(
        all.build_extra(),
        "sort=newest&media=all&min_days=0&brand=Glow"
    );
    assert!(!all.is_narrow());
}

#[test]
fn count_changed_filters() {
    let count = |source: &str, extra: &str| AdChoice::read(source, extra).count_changes();
    assert_eq!(count(ALL_SOURCES, "sort=running&media=all&min_days=30"), 0);
    assert_eq!(count("meta_ads", "sort=newest&media=video&min_days=0"), 4);
    assert_eq!(
        count(
            ALL_SOURCES,
            "sort=running&media=image&min_days=30&brand=Glow"
        ),
        1
    );
}
