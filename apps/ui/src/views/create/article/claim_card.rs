use dioxus::prelude::*;

use crate::api::post_calls::save_claim;
use crate::api::post_types::ClaimChoice;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;
use crate::browser::move_to_title;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::article::article_words::format_open_claims;
use crate::views::create::article::article_words::is_unproven;
use crate::views::create::article::article_words::list_unproven;
use crate::views::create::ShowOpenClaim;

const BUTTON: &str = "h-12 cursor-pointer rounded-lg border border-foreground/40 px-3 text-base \
    font-semibold text-foreground hover:bg-background disabled:cursor-not-allowed disabled:opacity-60";

fn use_remove_tap(
    attempt: Attempt,
    id: String,
    on_change: EventHandler<Post>,
) -> Callback<Vec<String>> {
    use_callback(move |sentences: Vec<String>| {
        let id = id.clone();
        attempt.start(async move {
            for sentence in sentences {
                let request = ClaimRequest {
                    sentence,
                    choice: ClaimChoice::Remove,
                    link: None,
                };
                on_change.call(save_claim(&id, &request).await?);
            }
            move_to_title();
            Ok(())
        });
    })
}

#[component]
pub fn ShowClaimCard(
    post: Post,
    on_change: EventHandler<Post>,
    on_edit: EventHandler<String>,
) -> Element {
    let attempt = use_attempt();
    let on_remove = use_remove_tap(attempt, post.id.clone(), on_change);
    let Some(claim) = post.claims.first().cloned() else {
        return rsx! {};
    };
    if !is_unproven(&claim) {
        return rsx! { ShowOpenClaim { post } };
    }
    let sentence = claim.sentence.clone();
    let wanted = claim.sentence.clone();
    let all = list_unproven(&post);
    let count = all.len();
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-bold leading-7 text-foreground", "{format_open_claims(post.claims.len())}" }
                p { class: "break-words text-base leading-6 text-foreground/80", "\u{201c}{claim.sentence}\u{201d}" }
            }
            div { class: "grid grid-cols-2 gap-3",
                button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: move |_| on_remove.call(vec![sentence.clone()]), "Take it out" }
                button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: move |_| on_edit.call(wanted.clone()), "Change it" }
            }
            if count > 1 {
                button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: move |_| on_remove.call(all.clone()), "Take out all {count}" }
            }
            ShowProblemBox { attempt }
        }
    }
}
