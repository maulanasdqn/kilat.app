use super::*;

fn build_country(code: &str) -> Country {
    Country {
        code: code.to_string(),
        name: code.to_string(),
    }
}

#[test]
fn select_three_countries() {
    let mut picked = Vec::new();
    for code in ["US", "DE", "FR", "IT"] {
        set_picked(&mut picked, build_country(code));
    }
    assert_eq!(picked.len(), MAX_COUNTRIES);
    set_picked(&mut picked, build_country("US"));
    assert_eq!(picked, [build_country("DE"), build_country("FR")]);
}

#[test]
fn show_shipped_countries_first() {
    let countries = ["US", "DE", "FR"].map(build_country);
    let (near, rest) = sort_shipped_first(&countries, &["FR".to_string(), "US".to_string()]);
    assert_eq!(near, ["US", "FR"].map(build_country));
    assert_eq!(rest, [build_country("DE")]);
}
