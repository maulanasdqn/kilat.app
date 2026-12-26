use super::*;

fn list_names(colors: &[&str]) -> Vec<String> {
    let colors: Vec<String> = colors.iter().map(ToString::to_string).collect();
    let colors = list_card_colors(&colors).into_iter();
    colors.map(|color| color.name).collect()
}

#[test]
fn use_brand_colors() {
    let names = list_names(&["#0D3B32", "#E8B04A"]);
    assert_eq!(names, ["Green", "Yellow", "Light"]);
    let names = list_names(&["#E8B04A"]);
    assert_eq!(names, ["Yellow", "Dark", "Light"]);
    let names = list_names(&["#1D4ED8", "#1D4ED9", "#93C5FD", "#FF0000"]);
    assert_eq!(names, ["Dark blue", "Light blue", "Light"]);
    let names = list_names(&["#FFD166", "#FF99AA"]);
    assert_eq!(names, ["Yellow", "Pink", "Dark"]);
}

#[test]
fn use_simple_names() {
    let names = list_names(&["#8B5A2B", "#DC2626"]);
    assert_eq!(names[..2], ["Brown", "Red"]);
    let names = list_names(&["#7C3AED", "#EC4899"]);
    assert_eq!(names[..2], ["Purple", "Pink"]);
    let names = list_names(&["#0D9488", "#F97316"]);
    assert_eq!(names[..2], ["Teal", "Orange"]);
}

#[test]
fn use_plain_colors() {
    assert_eq!(list_names(&[]), ["Dark", "Light"]);
    let names = list_names(&["#FFFFFF", "#111", "nothing"]);
    assert_eq!(names, ["Dark", "Light"]);
}
