use super::*;
use crate::domain::post::{PostProof, PostWords};

fn build_post(text: &str) -> Post {
    serde_json::from_value(serde_json::json!({
        "id": uuid::Uuid::new_v4(), "language": "English", "state": "ready",
        "product": { "title": "House Blend", "price": 1400, "currency": "USD",
            "link": "https://glow.com/products/house" },
        "words": PostWords { first_line: "Fresh beans.".into(), text: text.into(),
            last_line: "Try one bag for $14.".into() },
        "started_at": Utc::now(), "created_at": Utc::now(),
    }))
    .expect("The post is not valid.")
}

fn build_found(price: i64) -> ProductRead {
    ProductRead::Found {
        price,
        choices: "Size: 250 g, 1 kg".to_string(),
        description: String::new(),
        photos: Vec::new(),
        stock: ProductStock::default(),
    }
}

#[test]
fn find_old_price() {
    let now = Utc::now();
    let post = build_post("Roasted on Monday.");
    assert!(post.is_price_old(now));
    let read = build_price_post(post.clone(), &build_found(1_400), now);
    assert!(read.claims.is_empty());
    assert!(!read.is_price_old(now));
    assert!(read.is_price_old(now + Duration::hours(13)));
    let end = read.find_price_end(now).expect("The price has no end.");
    assert!(!read.is_price_old(end - Duration::minutes(1)) && read.is_price_old(end));
    assert_eq!(read.find_price_end(end), None);
    let mut plain = post;
    plain.words.last_line = "Try one bag.".to_string();
    assert!(!plain.is_price_old(now));
}

#[test]
fn stop_old_price() {
    let post = build_post("Pour 14 g of water.");
    let read = build_price_post(post, &build_found(1_700), Utc::now());
    let [water, last] = read.claims.as_slice() else {
        panic!("The post has {} claims.", read.claims.len());
    };
    assert_eq!(last.true_sentence.as_deref(), Some("Try one bag for $17."));
    assert!(!last.can_accept());
    assert!(water.true_sentence.is_none() && water.can_accept());
    assert_eq!(read.product.price, Some(1_700));
}

#[test]
fn build_doubt_without_shop() {
    let mut post = build_post("Fresh.");
    post.proofs = vec![PostProof {
        sentence: "Try one bag for $14.".to_string(),
        link: None,
    }];
    for (read, doubt) in [
        (ProductRead::Unread, PriceDoubt::Unread),
        (ProductRead::Gone, PriceDoubt::Gone),
    ] {
        let asked = build_price_post(post.clone(), &read, Utc::now());
        let price = asked.claims[0].price;
        assert_eq!(price.map(|price| price.doubt), Some(doubt));
        assert!(asked.claims[0].can_accept() && asked.proofs.is_empty());
        assert!(!asked.is_price_old(Utc::now()));
    }
}

#[test]
fn update_open_claim_price() {
    let mut post = build_post("Fresh.");
    post.claims = vec![PostClaim {
        true_sentence: Some("One bag costs $14.".to_string()),
        ..PostClaim::build("Try one bag for $14.")
    }];
    let read = build_price_post(post, &build_found(1_700), Utc::now());
    let claim = &read.claims[0];
    assert_eq!(claim.true_sentence.as_deref(), Some("One bag costs $17."));
    assert!(!claim.can_accept() && claim.price.is_some());
}

#[test]
fn read_longer_description() {
    let now = Utc::now();
    let mut product = build_post("Fresh.").product;
    product.description = "Fresh beans".to_string();
    let same = product.clone().build_read(&build_found(1_400), now);
    assert_eq!(same.build_text(), "Fresh beans\nSize: 250 g, 1 kg");
    let mut read = build_found(1_400);
    if let ProductRead::Found { description, .. } = &mut read {
        *description = "Fresh beans in a paper bag".to_string();
    }
    let longer = product.build_read(&read, now);
    assert_eq!(longer.description, "Fresh beans in a paper bag");
}
