use dioxus::prelude::*;

use crate::api::post_types::ClaimChoice;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::create::build_claim_text;
use crate::views::create::MAIN;
use crate::views::publish::SECOND;

const LINK_FIELD: &str = "card-proof";

#[component]
pub fn ShowCardClaim(
    post: Post,
    claim: PostClaim,
    attempt: Attempt,
    on_proof: EventHandler<ClaimRequest>,
    on_edit: EventHandler<()>,
) -> Element {
    let is_busy = attempt.is_running();
    let mut link = use_signal(String::new);
    let text = build_claim_text(&post, &claim);
    let (choice, label) = if claim.needs_link {
        (ClaimChoice::Proof, "Save the link")
    } else {
        (ClaimChoice::Yes, "Yes, it is true")
    };
    let sentence = claim.sentence.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_proof.call(ClaimRequest {
            sentence: sentence.clone(),
            choice,
            link: (choice == ClaimChoice::Proof).then_some(link()),
        });
    };
    rsx! {
        form { class: "flex flex-col gap-4 rounded-lg bg-muted p-5", novalidate: true, onsubmit: save,
            div { role: "alert", class: "flex flex-col gap-1",
                p { class: "text-lg font-bold leading-7 text-foreground", "{text.title}" }
                p { class: "break-words text-base leading-6 text-foreground", "“{claim.sentence}”" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{text.note}" }
            }
            if claim.needs_link {
                input { id: LINK_FIELD, class: "{FIELD} placeholder:text-muted-foreground", r#type: "text", inputmode: "url", autocapitalize: "none", aria_label: "Link to the proof", placeholder: "https://", value: "{link}", oninput: move |event| link.set(event.value()) }
            }
            ShowProblemBox { attempt }
            button { r#type: "submit", class: MAIN, disabled: is_busy, "{label}" }
            button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| on_edit.call(()), "Change the words" }
        }
    }
}
