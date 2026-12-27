use crate::api::post_types::ClaimChoice;
use crate::api::post_types::PostClaim;
use crate::api::post_types::PriceDoubt;
use crate::views::create::set_small_start;

const OWN_NOTE: &str = "You wrote this. Your site does not say it yet";
const LINK_NOTE: &str = "This is a promise about health or money. A link must show it";
const UNREAD_NOTE: &str = "kilat could not read your shop now";
const GONE_NOTE: &str = "Your shop does not show this product now";
const CHANGED_NOTE: &str = "Your shop has a new price";
const RIGHT_TODAY: &str = "Is this price right today?";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckText {
    pub title: &'static str,
    pub note: String,
    pub choice: ClaimChoice,
    pub label: &'static str,
    pub new_sentence: Option<String>,
}

fn build_price_note(claim: &PostClaim, shop_price: Option<&str>) -> Option<(&'static str, String)> {
    let doubt = claim.price?.doubt;
    Some(match doubt {
        PriceDoubt::Changed => {
            let note =
                shop_price.map(|price| format!("Your shop says {} today", set_small_start(price)));
            let note = note.unwrap_or_else(|| CHANGED_NOTE.to_string());
            ("The price is different now", note)
        }
        PriceDoubt::Unread => (RIGHT_TODAY, UNREAD_NOTE.to_string()),
        PriceDoubt::Gone => (RIGHT_TODAY, GONE_NOTE.to_string()),
    })
}

pub fn build_check_text(claim: &PostClaim, shop_price: Option<&str>) -> CheckText {
    let new_sentence = claim.true_sentence.clone().filter(|_| !claim.is_own);
    let (choice, label) = if new_sentence.is_some() {
        (ClaimChoice::True, "Use the new sentence")
    } else if claim.needs_link {
        (ClaimChoice::Proof, "Save the link")
    } else {
        (ClaimChoice::Yes, "Yes, it is true")
    };
    let own_note = if claim.needs_link {
        LINK_NOTE
    } else {
        OWN_NOTE
    };
    let own = ("Is this true for your brand?", own_note.to_string());
    let (title, note) = build_price_note(claim, shop_price).unwrap_or(own);
    CheckText {
        title,
        note,
        choice,
        label,
        new_sentence,
    }
}

#[cfg(test)]
#[path = "check_text_tests.rs"]
mod tests;
