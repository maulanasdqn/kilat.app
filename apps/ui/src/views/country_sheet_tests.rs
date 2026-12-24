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
