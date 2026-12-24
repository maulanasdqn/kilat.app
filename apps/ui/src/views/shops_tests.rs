use super::*;

#[test]
fn build_new_shop_age() {
    assert_eq!(
        build_shop_view("new"),
        "sort=launches&opened_within_days=365"
    );
    assert_eq!(build_shop_view("ads"), "sort=ads");
}

#[test]
fn find_title_of_preset() {
    assert_eq!(find_preset_title("ads"), "The most ads first");
    assert_eq!(find_preset_title("unknown"), "The most new products first");
}
