use dioxus::prelude::*;

use crate::api::post_calls::save_claim;
use crate::api::post_types::ClaimChoice;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::post_words::format_claim_count;
use crate::views::create::post_words::format_other_sentences;

const LINK_NOTE: &str = "This is a promise about health or money. A link must show it";
const OWN_NOTE: &str = "You wrote this. Your shop page does not say it yet";
const YES_DETAIL: &str =
    "You can post it. We ask again in your next post, because an offer can end";

fn get_button_label(choice: ClaimChoice) -> &'static str {
    match choice {
        ClaimChoice::True => "Use the new sentence",
        ClaimChoice::Proof => "Save the link",
        ClaimChoice::Remove => "Remove the sentence",
        ClaimChoice::Yes => "Keep the sentence",
        ClaimChoice::Edit => "Change the words",
    }
}

pub fn find_first_choice(claim: &PostClaim) -> ClaimChoice {
    match (claim.is_own, claim.needs_link) {
        (true, true) => ClaimChoice::Proof,
        (true, false) => ClaimChoice::Yes,
        _ if claim.true_sentence.is_some() => ClaimChoice::True,
        _ => ClaimChoice::Remove,
    }
}

#[component]
pub fn ShowClaimCheck(
    post: Post,
    on_change: EventHandler<Post>,
    on_edit: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let claim = post.claims[0].clone();
    let first = find_first_choice(&claim);
    let (choice, link) = (use_signal(|| first), use_signal(String::new));
    let sentence = claim.sentence.clone();
    let id = post.id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        if choice() == ClaimChoice::Edit {
            return on_edit.call(());
        }
        let id = id.clone();
        let request = ClaimRequest {
            sentence: sentence.clone(),
            choice: choice(),
            link: (choice() == ClaimChoice::Proof).then_some(link()),
        };
        attempt.start(async move {
            on_change.call(save_claim(&id, &request).await?);
            Ok(())
        });
    };
    rsx! {
        ShowBackButton { on_close }
        if claim.is_own {
            ShowOwnTop { claim: claim.clone() }
        } else {
            ShowClaimTop { post: post.clone() }
        }
        form { class: "flex flex-col gap-3", novalidate: true, onsubmit: save,
            ShowClaimChoices { claim, choice, link }
            ShowProblemBox { attempt }
            div { class: "pt-3", ShowSubmitButton { label: get_button_label(choice()), is_running: attempt.is_running() } }
        }
    }
}

#[component]
fn ShowBackButton(on_close: EventHandler<()>) -> Element {
    rsx! {
        button { r#type: "button", class: "inline-flex w-fit cursor-pointer items-center gap-2 py-2.5 text-base font-semibold text-foreground hover:underline", onclick: move |_| on_close.call(()),
            ShowIcon { name: IconName::ArrowLeft }
            "Your post"
        }
    }
}

#[component]
fn ShowClaimChoices(
    claim: PostClaim,
    choice: Signal<ClaimChoice>,
    link: Signal<String>,
) -> Element {
    let has_yes = claim.is_own && !claim.needs_link;
    let new = claim.true_sentence.filter(|_| !claim.is_own);
    rsx! {
        if has_yes {
            ShowClaimChoice { value: ClaimChoice::Yes, choice, label: "Yes, it is true", detail: YES_DETAIL }
        } else {
            if let Some(new) = new {
                ShowClaimChoice { value: ClaimChoice::True, choice, label: "Say it in a way that is true", detail: new }
            }
            ShowClaimChoice { value: ClaimChoice::Proof, choice, label: "I have proof, add a link" }
            if choice() == ClaimChoice::Proof {
                input { class: "{FIELD} placeholder:text-muted-foreground", r#type: "text", inputmode: "url", autocapitalize: "none", aria_label: "Link to the proof", placeholder: "https://", value: "{link}", oninput: move |event| link.set(event.value()) }
            }
        }
        if claim.is_own {
            ShowClaimChoice { value: ClaimChoice::Edit, choice, label: "Change the words" }
        }
        ShowClaimChoice { value: ClaimChoice::Remove, choice, label: "Remove the sentence" }
    }
}

#[component]
fn ShowOwnTop(claim: PostClaim) -> Element {
    let note = if claim.needs_link {
        LINK_NOTE
    } else {
        OWN_NOTE
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "Is this true for your shop?" }
            p { class: "text-base leading-6 text-muted-foreground", "{note}" }
        }
        p { class: "break-words rounded-lg bg-muted p-5 text-lg font-bold leading-7 text-foreground", "{claim.sentence}" }
    }
}

#[component]
fn ShowClaimTop(post: Post) -> Element {
    let others = format_other_sentences(&post);
    let title = format_claim_count(post.claims.len());
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "{title}" }
            if let Some(others) = others {
                p { class: "text-base leading-6 text-muted-foreground", "{others}" }
            }
        }
        div { class: "flex flex-col gap-2 rounded-lg bg-muted p-5",
            p { class: "break-words text-lg font-bold leading-7 text-foreground", "{post.claims[0].sentence}" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Your shop does not say this, and we found no proof. We do not post it like this" }
        }
    }
}

#[component]
fn ShowClaimChoice(
    value: ClaimChoice,
    choice: Signal<ClaimChoice>,
    label: &'static str,
    #[props(default)] detail: String,
) -> Element {
    let is_chosen = choice() == value;
    let look = if is_chosen {
        "border-primary"
    } else {
        "border-foreground/40"
    };
    rsx! {
        label { class: "flex cursor-pointer items-start gap-3 rounded-lg border p-4 focus-within:ring-2 focus-within:ring-ring {look}",
            input { class: "mt-1 size-4 accent-primary", r#type: "radio", name: "claim-choice", checked: is_chosen, onchange: move |_| choice.set(value) }
            span { class: "flex min-w-0 flex-col gap-1",
                span { class: "text-base font-semibold leading-6 text-foreground", "{label}" }
                if !detail.is_empty() {
                    span { class: "break-words text-base leading-6 text-muted-foreground", "{detail}" }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "claim_tests.rs"]
mod tests;
