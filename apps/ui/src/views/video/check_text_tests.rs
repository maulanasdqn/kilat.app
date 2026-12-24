use super::*;
use crate::api::post_types::ClaimPrice;

fn build_claim(doubt: Option<PriceDoubt>) -> PostClaim {
    PostClaim {
        sentence: "Fresh coffee for $14.".to_string(),
        true_sentence: None,
        is_own: true,
        needs_link: false,
        price: doubt.map(|doubt| ClaimPrice { doubt }),
    }
}

#[test]
fn show_new_price() {
    let claim = PostClaim {
        true_sentence: Some("Fresh coffee for $17.".to_string()),
        is_own: false,
        ..build_claim(Some(PriceDoubt::Changed))
    };
    let text = build_check_text(&claim, Some("$17.00"));
    assert_eq!(text.title, "The price is different now");
    assert_eq!(text.note, "Your shop says $17.00 today");
    assert_eq!(text.label, "Use the new sentence");
    assert_eq!(text.choice, ClaimChoice::True);
    assert_eq!(text.new_sentence, claim.true_sentence);
}

#[test]
fn show_own_sentence() {
    let text = build_check_text(&build_claim(Some(PriceDoubt::Unread)), None);
    assert_eq!((text.title, text.choice), (RIGHT_TODAY, ClaimChoice::Yes));
    let mut claim = build_claim(None);
    assert_eq!(build_check_text(&claim, None).note, OWN_NOTE);
    claim.needs_link = true;
    let text = build_check_text(&claim, None);
    assert_eq!(
        (text.label, text.choice),
        ("Save the link", ClaimChoice::Proof)
    );
}
