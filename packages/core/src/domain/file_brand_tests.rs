use super::*;

fn build_details(website: &str, colors: &[&str]) -> BrandDetails {
    BrandDetails {
        name: " Northbeam ".to_string(),
        website: Some(website.to_string()),
        colors: colors.iter().map(ToString::to_string).collect(),
        ..BrandDetails::default()
    }
}

#[test]
fn build_brand_of_file() {
    let details = build_details(
        "https://www.northbeam.example/shop?a=1",
        &["red", "#7a4a20"],
    );
    let brand = FileBrand::build(&details).expect("The brand is missing.");
    assert_eq!(brand.name, "Northbeam");
    assert_eq!(brand.address.as_deref(), Some("northbeam.example"));
    assert_eq!(brand.color, Some([0x7a, 0x4a, 0x20]));
    let brand = FileBrand::build(&build_details("", &["#fa0"]));
    let brand = brand.expect("The brand is missing.");
    assert_eq!((brand.address, brand.color), (None, Some([255, 170, 0])));
    assert_eq!(FileBrand::build(&BrandDetails::default()), None);
}

#[test]
fn reject_wrong_colors() {
    for color in ["", "#", "#12", "#12345g", "#1234567", "#éé", "rgb(1,2,3)"] {
        assert_eq!(parse_color(color), None, "{color}");
    }
}
