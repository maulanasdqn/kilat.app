use super::*;

fn build_claim(is_own: bool, needs_link: bool) -> PostClaim {
    PostClaim {
        sentence: "20% off this week.".to_string(),
        true_sentence: None,
        is_own,
        needs_link,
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
