use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::views::create::claim_text::build_card_title;

#[component]
pub fn ShowOpenClaim(post: Post) -> Element {
    let Some(claim) = post.claims.first().or(post.video.claims.first()) else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex flex-col gap-1 rounded-lg border border-warning p-4",
            p { class: "text-base font-semibold leading-6 text-warning", "{build_card_title(&post, claim)}" }
            p { class: "break-words text-base leading-6 text-foreground", "{claim.sentence}" }
        }
    }
}
