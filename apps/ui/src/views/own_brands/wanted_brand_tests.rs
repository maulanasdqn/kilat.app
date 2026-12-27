use super::*;

fn build_told(name: &str) -> NewBrand {
    NewBrand::Told {
        name: name.to_string(),
        offer: "Budget apps".to_string(),
        way: String::new(),
    }
}

#[test]
fn show_wanted_name() {
    let site = NewBrand::Site("https://www.tallyjar.example/pricing".to_string());
    assert_eq!(site.format_name(), "tallyjar.example");
    assert_eq!(site.get_word(), "address");
    let told = build_told(" Tally Jar ");
    assert_eq!(told.format_name(), "Tally Jar");
    assert_eq!(told.get_word(), "name");
}

#[test]
fn stop_wrong_address() {
    let validate = |address: &str| NewBrand::Site(address.to_string()).validate();
    assert!(validate("tallyjar.example").is_ok());
    let problem = validate("tally jar").unwrap_err();
    assert_eq!(problem.title, "Write it like yourshop.com");
    let problem = validate("instagram.com/tallyjar").unwrap_err();
    assert_eq!(problem.title, "kilat cannot read this page");
    assert!(build_told("Tally Jar").validate().is_ok());
    let problem = build_told(" ").validate().unwrap_err();
    assert_eq!(problem.title, "Write the name of the brand");
}
