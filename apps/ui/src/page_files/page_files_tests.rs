use super::*;

#[test]
fn list_manifest_icons() {
    let manifest: serde_json::Value =
        serde_json::from_slice(TEXTS[0].2).expect("The manifest is not valid.");
    assert_eq!(manifest["display"], "standalone");
    let icons = manifest["icons"].as_array().expect("There are no icons.");
    for icon in icons {
        let path = icon["src"].as_str().unwrap_or_default();
        assert!(PICTURES.iter().any(|file| file.0 == path), "{path}");
    }
}
