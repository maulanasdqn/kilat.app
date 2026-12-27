use super::*;

const PROMISE: &str = "Our wax cures acne";
const PLAIN: &str = "We pour each candle by hand";

fn build_details(links: &[(&str, &str)]) -> BrandDetails {
    let links = links.iter().map(|(fact, link)| FactLink {
        fact: (*fact).to_string(),
        link: (*link).to_string(),
    });
    BrandDetails {
        offer: "Soy candles".to_string(),
        facts: BrandFacts {
            way_to_buy: "Earn money with us".to_string(),
            price: "Less pain from $8".to_string(),
            others: vec![PROMISE.to_string(), PLAIN.to_string()],
            links: links.collect(),
        },
        ..BrandDetails::default()
    }
}

#[test]
fn hide_promise_without_link() {
    let details = build_details(&[]);
    let open = ["Earn money with us", "Less pain from $8", PROMISE];
    assert_eq!(details.list_open_facts(), open);
    let safe = details.build_safe_facts();
    assert_eq!(safe.list_lines(), [PLAIN]);
    assert_eq!(safe.way_to_buy, "");
    assert_eq!(details.facts.others.len(), 2);
}

#[test]
fn use_promise_with_link() {
    let details = build_details(&[(PROMISE, "https://example.com/study")]);
    assert_eq!(details.build_safe_facts().others, [PROMISE, PLAIN]);
    let known = BrandDetails {
        offer: "Wax against pain".to_string(),
        ..build_details(&[])
    };
    assert_eq!(known.build_safe_facts().price, "Less pain from $8");
}

#[test]
fn remove_links_of_facts() {
    let old = [
        (PROMISE, " https://example.com "),
        (PROMISE, "https://second.example"),
        ("Gone", "https://example.com"),
        (PLAIN, " "),
    ];
    let clean = build_details(&old).build_clean();
    let expected = FactLink {
        fact: PROMISE.to_string(),
        link: "https://example.com".to_string(),
    };
    assert_eq!(clean.facts.links, [expected]);
    assert!(clean.facts.validate().is_ok());
    let wrong = build_details(&[(PROMISE, "my friend")]).build_clean();
    assert!(wrong.facts.validate().is_err());
}

#[test]
fn build_links_from_site() {
    let details = build_details(&[]);
    let facts = details.facts.build_from_site("candles.example");
    let linked: Vec<&str> = facts.links.iter().map(|row| row.fact.as_str()).collect();
    assert_eq!(linked, ["Less pain from $8", PROMISE]);
    assert_eq!(facts.links[0].link, "https://candles.example");
}
