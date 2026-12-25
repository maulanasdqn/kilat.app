use super::*;

fn find(title: &str, body: Option<&str>) -> Option<AdOpening> {
    let draft = serde_json::json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": title, "body": body,
    });
    find_ad_opening(&serde_json::from_value(draft).expect("The ad is not valid."))
}

#[test]
fn find_opening_of_ad() {
    let person = Some(AdOpening::Person);
    let offer = Some(AdOpening::Offer);
    let question = Some(AdOpening::Question);
    assert_eq!(find("“Best cup of my life”", None), person);
    assert_eq!(find("I drink this each day", None), person);
    assert_eq!(find("Ich trinke ihn jeden Tag", None), person);
    assert_eq!(find("Coffee for two, $24", None), offer);
    assert_eq!(find("20% on all beans", None), offer);
    assert_eq!(find("Ein Geschenk für Papa", None), offer);
    assert_eq!(find("Why does it taste bitter?", None), question);
    assert_eq!(
        find("3 ways to a better cup", None),
        Some(AdOpening::Number)
    );
    assert_eq!(find("Free shipping this week", None), offer);
    assert_eq!(find("Sugar free coffee", None), None);
    assert_eq!(find("We roast on Monday", None), None);
    assert_eq!(find("Fresh beans on Monday", None), None);
}

#[test]
fn read_first_line() {
    let body = Some("\nIs your bag old?\nSave $5 today");
    assert_eq!(find("Shop now", body), Some(AdOpening::Question));
}
