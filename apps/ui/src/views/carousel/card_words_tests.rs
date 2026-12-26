use super::*;

fn build_card(large: &str) -> Card {
    Card {
        large: large.to_string(),
        small: String::new(),
        color: "#141414".to_string(),
        image_key: None,
    }
}

#[test]
fn find_place_on_phone() {
    let find = |left: f64| find_shown_place((left, 350.0, 1480.0), 5);
    assert_eq!(find(0.0), 0);
    assert_eq!(find(140.0), 0);
    assert_eq!(find(292.0), 1);
    assert_eq!(find(876.0), 3);
    assert_eq!(find(1098.0), 4);
    let small = |left: f64| find_shown_place((left, 390.0, 1200.0), 5);
    assert_eq!((small(236.0), small(708.0)), (1, 3));
    assert_eq!(find_shown_place((0.0, 672.0, 572.0), 2), 1);
}

#[test]
fn count_letters_left() {
    let text = "Uneven grounds taste of two things";
    assert_eq!(format_large_left(text), "26 letters left");
    assert_eq!(format_large_left(&"a".repeat(59)), "1 letter left");
    assert_eq!(format_small_left("Small"), "You can leave it empty");
    assert_eq!(format_small_left(&"a".repeat(80)), "10 letters left");
}

#[test]
fn use_readable_words() {
    let find = |color: &str| {
        get_words_color(&CardColor {
            name: String::new(),
            color: color.to_string(),
        })
    };
    assert_eq!(find("#E8B04A"), "#000000");
    assert_eq!(find("#0D3B32"), "#FFFFFF");
    assert_eq!(find("wrong"), "#FFFFFF");
}

#[test]
fn update_card_list() {
    let cards = [build_card("One"), build_card("Two"), build_card("Three")];
    let changed = replace_card(&cards, (1, &build_card(" New ")));
    assert_eq!(changed[1].large, "New");
    let fewer = remove_card(&cards, 0).unwrap_or_default();
    assert_eq!(fewer[0].large, "Two");
    assert_eq!(remove_card(&fewer, 0), None);
}
