use crate::api::post_types::ClaimChoice;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::api::post_types::PriceDoubt;
use crate::views::create::post_words::format_claim_count;
use crate::views::format::format_price;

const OPEN_NOTE: &str =
    "Your shop does not say this, and we found no proof. We do not post it like this";

pub fn format_brand_words(post: &Post, text: &str) -> String {
    if post.product.id.is_some() {
        return text.to_string();
    }
    let text = text.replace("Your shop page", "Your site");
    let text = text.replace("Your shop", "Your site");
    text.replace("your shop", "your brand")
}

pub struct ClaimText {
    pub title: String,
    pub note: String,
}

fn build_price_text(post: &Post, doubt: PriceDoubt) -> ClaimText {
    let price = format_price(post.product.price, &post.product.currency);
    let (title, note) = match doubt {
        PriceDoubt::Changed => (
            "The price is different now",
            format!("Your shop says {price} today"),
        ),
        PriceDoubt::Unread => (
            "Is this price right today?",
            "kilat could not read your shop now".to_string(),
        ),
        PriceDoubt::Gone => (
            "Is this price right today?",
            "Your shop does not show this product now".to_string(),
        ),
    };
    ClaimText {
        title: title.to_string(),
        note,
    }
}

pub fn build_claim_text(post: &Post, claim: &PostClaim) -> ClaimText {
    if let Some(price) = claim.price {
        return build_price_text(post, price.doubt);
    }
    let (title, note) = match (claim.is_own, claim.needs_link) {
        (true, true) => (
            "Is this true for your shop?".to_string(),
            "This is a promise about health or money. A link must show it",
        ),
        (true, false) => (
            "Is this true for your shop?".to_string(),
            "You wrote this. Your shop page does not say it yet",
        ),
        (false, _) => (format_claim_count(post.claims.len()), OPEN_NOTE),
    };
    ClaimText {
        title: format_brand_words(post, &title),
        note: format_brand_words(post, note),
    }
}

pub fn build_card_title(post: &Post, claim: &PostClaim) -> String {
    if claim.is_own || claim.price.is_some() {
        return build_claim_text(post, claim).title;
    }
    format_brand_words(post, "Your shop does not say this")
}

pub fn get_button_label(choice: ClaimChoice) -> &'static str {
    match choice {
        ClaimChoice::True => "Use the new sentence",
        ClaimChoice::Proof => "Save the link",
        ClaimChoice::Remove => "Remove the sentence",
        ClaimChoice::Yes => "Keep the sentence",
        ClaimChoice::Edit => "Change the words",
    }
}

pub fn list_choices(claim: &PostClaim) -> Vec<ClaimChoice> {
    let has_new = claim.true_sentence.is_some() && !claim.is_own;
    let choices = [
        (ClaimChoice::Yes, claim.is_own && !claim.needs_link),
        (ClaimChoice::True, has_new),
        (
            ClaimChoice::Proof,
            claim.price.is_none() && (!claim.is_own || claim.needs_link),
        ),
        (ClaimChoice::Edit, claim.is_own || claim.price.is_some()),
        (ClaimChoice::Remove, true),
    ];
    let open = choices.into_iter().filter(|(_, is_open)| *is_open);
    open.map(|(choice, _)| choice).collect()
}

pub fn find_first_choice(claim: &PostClaim) -> ClaimChoice {
    let choices = list_choices(claim);
    let is_safe = |choice: &ClaimChoice| claim.is_own || *choice != ClaimChoice::Proof;
    let first = choices.into_iter().find(is_safe);
    match first {
        Some(ClaimChoice::Edit) if !claim.is_own => ClaimChoice::Remove,
        first => first.unwrap_or(ClaimChoice::Remove),
    }
}

#[cfg(test)]
#[path = "claim_tests.rs"]
mod tests;
