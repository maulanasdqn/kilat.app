use super::*;

#[test]
fn build_view_country_codes() {
    let countries = ["US", "DE"].map(|code| Country {
        code: code.to_string(),
        name: String::new(),
    });
    assert_eq!(build_market_view(&countries), "country=US%2CDE");
    assert_eq!(build_market_view(&[]), "");
}

#[test]
fn build_path_without_view() {
    assert_eq!(add_view("/ads?page=1", ""), "/ads?page=1");
    assert_eq!(
        add_view("/ads?page=1", "country=US"),
        "/ads?page=1&country=US"
    );
}
