use super::*;

fn build_list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

#[test]
fn puts_common_niches_first() {
    let shops = vec![
        build_list(&["Serum", "Balm"]),
        build_list(&["Toner", "Serum"]),
        build_list(&["Toner", "Serum"]),
    ];
    assert_eq!(build_top_niches(shops, 2), ["Serum", "Toner"]);
}

#[test]
fn builds_no_niche_from_no_shop() {
    assert!(build_top_niches(Vec::new(), 6).is_empty());
}
