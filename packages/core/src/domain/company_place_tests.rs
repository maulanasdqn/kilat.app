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
    let find = |text: &str| CompanyPlace::find(("a@fern.com", None), Some(&build_site(text)));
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
    let place = CompanyPlace::find(("a@hof.de", None), Some(&abroad));
    assert_eq!(place, CompanyPlace::Other);
}

#[test]
fn read_own_website() {
    let read = |text: &str| read_website(text).ok();
    let same = |host: &str| Some(host.to_string());
    assert_eq!(
        read(" https://CornerBakery.com/menu?a=1 "),
        same("cornerbakery.com")
    );
    assert_eq!(read("www.fern.co.uk"), same("www.fern.co.uk"));
    assert_eq!(read(" "), same(""));
    for wrong in [
        "bakery",
        "10.0.0.1",
        "shop.internal",
        "gmail.com",
        "www.instagram.com/bakery",
        "a b.com",
        "fern.com:22",
    ] {
        assert_eq!(read(wrong), None, "{wrong}");
    }
}

#[test]
fn find_card_website() {
    let build = |email: &str, website: Option<&str>| CardFields {
        email: email.to_string(),
        website: website.map(String::from),
        ..CardFields::default()
    };
    let own = build("a@fern.com", None);
    assert_eq!(own.find_website().as_deref(), Some("fern.com"));
    assert!(!own.has_open_website());
    let free = build("fern@gmail.com", None);
    assert!(free.has_open_website());
    let none = build("a@fern.com", Some(""));
    assert_eq!(
        (none.find_website(), none.has_open_website()),
        (None, false)
    );
    let told = build("fern@gmail.com", Some("fern.com"));
    assert_eq!(told.find_website().as_deref(), Some("fern.com"));
}
