use dioxus::prelude::*;

use crate::api::post_calls::save_claim;
use crate::api::post_types::ClaimChoice;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::claim_text::build_claim_text;
use crate::views::create::claim_text::find_first_choice;
use crate::views::create::claim_text::get_button_label;
use crate::views::create::claim_text::list_choices;
use crate::views::create::post_words::format_other_sentences;

const PRICE_DETAIL: &str = "You can post it. We read your shop again on a later day";
const YES_DETAIL: &str =
    "You can post it. We ask again in your next post, because an offer can end";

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
        div { class: "flex flex-col gap-6", "data-step": "new",
            ShowBackButton { is_article: post.is_article(), on_close }
            ShowClaimTop { post: post.clone() }
        }
        form { class: "flex flex-col gap-3", novalidate: true, onsubmit: save,
            ShowClaimChoices { claim, choice, link }
            ShowClaimAction { attempt, choice }
        }
    }
}

#[component]
fn ShowClaimAction(attempt: Attempt, choice: Signal<ClaimChoice>) -> Element {
    rsx! {
        ShowActionBar { class: "mt-3 gap-3",
            ShowMainPart {
                ShowProblemBox { attempt }
                ShowSubmitButton { label: get_button_label(choice()), is_running: attempt.is_running() }
            }
        }
    }
}

#[component]
fn ShowBackButton(is_article: bool, on_close: EventHandler<()>) -> Element {
    let label = if is_article {
        "Your article"
    } else {
        "Your post"
    };
    rsx! {
        button { r#type: "button", class: "inline-flex w-fit cursor-pointer items-center gap-2 py-2.5 text-base font-semibold text-foreground hover:underline", onclick: move |_| on_close.call(()),
            ShowIcon { name: IconName::ArrowLeft }
            "{label}"
        }
    }
}

#[component]
fn ShowClaimChoices(
    claim: PostClaim,
    choice: Signal<ClaimChoice>,
    link: Signal<String>,
) -> Element {
    let new = claim.true_sentence.clone().unwrap_or_default();
    rsx! {
        for value in list_choices(&claim) {
            ShowClaimChoice { value, choice,
                label: get_choice_label(value),
                detail: match value {
                    ClaimChoice::Yes if claim.price.is_some() => PRICE_DETAIL.to_string(),
                    ClaimChoice::Yes => YES_DETAIL.to_string(),
                    ClaimChoice::True => new.clone(),
                    _ => String::new(),
                }
            }
            if value == ClaimChoice::Proof && choice() == value {
                input { class: "{FIELD} placeholder:text-muted-foreground", r#type: "text", inputmode: "url", autocapitalize: "none", aria_label: "Link to the proof", placeholder: "https://", value: "{link}", oninput: move |event| link.set(event.value()) }
            }
        }
    }
}

fn get_choice_label(choice: ClaimChoice) -> &'static str {
    match choice {
        ClaimChoice::Yes => "Yes, it is true",
        ClaimChoice::True => "Say it in a way that is true",
        ClaimChoice::Proof => "I have proof, add a link",
        ClaimChoice::Edit => "Change the words",
        ClaimChoice::Remove => "Remove the sentence",
    }
}

#[component]
fn ShowClaimTop(post: Post) -> Element {
    let claim = &post.claims[0];
    let text = build_claim_text(&post, claim);
    let is_open = !claim.is_own && claim.price.is_none();
    let others = format_other_sentences(&post).filter(|_| is_open);
    let (below_title, below_sentence) = if is_open {
        (others, Some(text.note))
    } else {
        (Some(text.note), None)
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "{text.title}" }
            if let Some(below) = below_title {
                p { class: "text-base leading-6 text-muted-foreground", "{below}" }
            }
        }
        div { class: "flex flex-col gap-2 rounded-lg bg-muted p-5",
            p { class: "break-words text-lg font-bold leading-7 text-foreground", "{claim.sentence}" }
            if let Some(below) = below_sentence {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{below}" }
            }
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
