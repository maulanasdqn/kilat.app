use super::*;

fn build_site(text: &str) -> SiteProfile {
    SiteProfile {
        texts: vec![text.to_string()],
        ..SiteProfile::default()
    }
}

#[test]
fn find_own_website() {
    let website = find_website(" Hello@FernHotel.com ");
    assert_eq!(website.as_deref(), Some("fernhotel.com"));
    assert_eq!(find_website("fern@gmail.com"), None);
    assert_eq!(find_website("fern"), None);
}

#[test]
fn find_place_by_address() {
    let find = CompanyPlace::find_by_address;
    assert_eq!(find("a@town.us"), CompanyPlace::InUs);
    assert_eq!(find("a@hof.de"), CompanyPlace::Other);
    assert_eq!(find("a@shop.co.uk"), CompanyPlace::Other);
    assert_eq!(find("a@start.io"), CompanyPlace::Unknown);
    assert_eq!(find("a@fern.com"), CompanyPlace::Unknown);
}

#[test]
fn find_place_by_site() {
    let find = |text: &str| CompanyPlace::find("a@fern.com", Some(&build_site(text)));
    assert_eq!(
        find("2 Pine Road, Salem, OR 97301-1234."),
        CompanyPlace::InUs
    );
    assert_eq!(
        find("Call us OR write to 97301 people"),
        CompanyPlace::Unknown
    );
    assert_eq!(find("Pine Road, Leeds LS1 4AP"), CompanyPlace::Unknown);
    let abroad = build_site("Salem, OR 97301");
    let place = CompanyPlace::find("a@hof.de", Some(&abroad));
    assert_eq!(place, CompanyPlace::Other);
}
