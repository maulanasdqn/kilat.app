use super::*;
use crate::api::post_types::ClaimPrice;

fn build_claim(is_own: bool, needs_link: bool) -> PostClaim {
    PostClaim {
        sentence: "20% off this week.".to_string(),
        true_sentence: None,
        is_own,
        needs_link,
        price: None,
    }
}

#[test]
fn start_with_safe_choice() {
    let find = |is_own, needs_link| find_first_choice(&build_claim(is_own, needs_link));
    assert_eq!(find(true, false), ClaimChoice::Yes);
    assert_eq!(find(true, true), ClaimChoice::Proof);
    assert_eq!(find(false, true), ClaimChoice::Remove);
    let known = PostClaim {
        true_sentence: Some("We roast on Monday.".to_string()),
        ..build_claim(false, false)
    };
    assert_eq!(find_first_choice(&known), ClaimChoice::True);
}

#[test]
fn hide_proof_for_old_price() {
    let price = |doubt| Some(ClaimPrice { doubt });
    let changed = PostClaim {
        true_sentence: Some("One bag for $17.".to_string()),
        price: price(PriceDoubt::Changed),
        ..build_claim(false, false)
    };
    let wanted = [ClaimChoice::True, ClaimChoice::Edit, ClaimChoice::Remove];
    assert_eq!(list_choices(&changed), wanted);
    assert_eq!(find_first_choice(&changed), ClaimChoice::True);
    let unread = PostClaim {
        price: price(PriceDoubt::Unread),
        ..build_claim(true, false)
    };
    let wanted = [ClaimChoice::Yes, ClaimChoice::Edit, ClaimChoice::Remove];
    assert_eq!(list_choices(&unread), wanted);
}

#[test]
fn format_words_without_shop() {
    let build = |id: Option<&str>| -> Post {
        serde_json::from_value(serde_json::json!({
            "id": "p1", "state": "ready", "problem": null, "claims": [], "used_at": null,
            "words": { "first_line": "", "text": "", "last_line": "" },
            "changes_left": 1, "sentence_count": 1,
            "product": { "id": id, "title": "Budget app", "price": null, "currency": "",
                "image_url": null, "image_key": null },
        }))
        .expect("The post is not valid.")
    };
    let text = "Your shop does not say this. Is this true for your shop?";
    assert_eq!(format_brand_words(&build(Some("a")), text), text);
    assert_eq!(
        format_brand_words(&build(None), text),
        "Your site does not say this. Is this true for your brand?"
    );
}
