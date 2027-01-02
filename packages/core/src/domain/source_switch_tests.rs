use super::*;

#[test]
fn close_all_meta_sources() {
    let switch = SourceSwitch::parse(" Meta, tiktok ").expect("The two names are correct.");
    for source in ["meta_ads", "meta_page", "facebook_page", "tiktok_profile"] {
        assert!(!switch.is_open(source), "{source}");
    }
    assert!(switch.is_open("google_ads"));
    assert!(switch.is_open("shopify"));
}

#[test]
fn open_all_sources() {
    for text in ["", " , "] {
        let switch = SourceSwitch::parse(text).expect("No name is correct.");
        assert!(switch.is_open("meta_ads"));
    }
    assert!(SourceSwitch::default().is_open("google_ads"));
}

#[test]
fn stop_unknown_source() {
    let error = SourceSwitch::parse("meta,facebok").expect_err("The name has an error.");
    assert!(error.to_string().contains("\"facebok\" is not a source"));
}
