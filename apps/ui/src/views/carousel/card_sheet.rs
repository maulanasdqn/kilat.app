use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::carousel_calls::save_cards;
use crate::api::carousel_types::Card;
use crate::api::carousel_types::Carousel;
use crate::api::carousel_types::MIN_CARDS;
use crate::api::post_types::ClaimRequest;
use crate::api::post_types::Post;
use crate::api::post_types::PostClaim;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowCloseButton;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::carousel::card_claim::ShowCardClaim;
use crate::views::carousel::card_fields::ShowCardFields;
use crate::views::carousel::card_fields::ShowPreview;
use crate::views::carousel::card_fields::LARGE_FIELD;
use crate::views::carousel::card_looks::ShowCardLooks;
use crate::views::carousel::card_remove::ShowRemoveButton;
use crate::views::carousel::card_words::replace_card;
use crate::views::create::LoadedPost;
use crate::views::create::MAIN;

pub type CardDraft = Signal<Option<(usize, Card)>>;

fn use_draft(mut draft: CardDraft, (place, cards): (usize, &[Card])) -> Signal<Card> {
    let first = use_hook(|| {
        let kept = draft.peek().clone().filter(|(old, _)| *old == place);
        kept.map_or_else(|| cards[place].clone(), |(_, card)| card)
    });
    let card = use_signal(move || first);
    use_effect(move || draft.set(Some((place, card()))));
    card
}

#[component]
pub fn ShowCardSheet(
    post: Post,
    carousel: Carousel,
    place: usize,
    draft: CardDraft,
    loaded: LoadedPost,
    on_close: EventHandler<()>,
) -> Element {
    let card = use_draft(draft, (place, &carousel.cards));
    let claim = use_signal(|| None::<PostClaim>);
    let attempt = use_attempt();
    let count = carousel.cards.len();
    let title = format!("Picture {} of {count}", place + 1);
    let save = use_card_saver(
        (&post.id, &carousel.cards),
        (place, card),
        (attempt, claim, draft, loaded, on_close),
    );
    rsx! {
        ShowSheet { label: title.clone(), place: SheetPlace::Page, on_close,
            ShowTop { title: title.clone(), on_close }
            div { class: "relative flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-5 pb-6 pt-4",
                ShowPreview { post: post.clone(), place, card }
                if let Some(open) = claim() {
                    ShowClaimBox { post: post.clone(), open, claim, attempt, on_proof: move |proof| save.call(Some(proof)) }
                } else {
                    ShowCardLooks { post: post.clone(), colors: carousel.colors.clone(), card }
                    ShowCardFields { card }
                    if count > MIN_CARDS {
                        ShowRemoveButton { id: post.id.clone(), cards: carousel.cards.clone(), place, attempt, draft, loaded, on_close }
                    }
                }
            }
            if claim.read().is_none() {
                ShowSaveBar { attempt, has_words: !card.read().large.trim().is_empty(), on_save: move |()| save.call(None) }
            }
        }
    }
}

#[component]
fn ShowTop(title: String, on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex shrink-0 items-center justify-between gap-3 px-5 pt-3",
            h2 { class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{title}" }
            ShowCloseButton { on_close }
        }
    }
}

type SheetEnd = (
    Attempt,
    Signal<Option<PostClaim>>,
    CardDraft,
    LoadedPost,
    EventHandler<()>,
);

fn use_card_saver(
    (id, cards): (&str, &[Card]),
    (place, card): (usize, Signal<Card>),
    (attempt, mut claim, mut draft, mut loaded, on_close): SheetEnd,
) -> Callback<Option<ClaimRequest>> {
    let (id, cards) = (id.to_string(), cards.to_vec());
    use_callback(move |proof: Option<ClaimRequest>| {
        let (id, cards) = (id.clone(), replace_card(&cards, (place, &card.peek())));
        attempt.start(async move {
            let answer = save_cards(&id, (&cards, proof.as_ref())).await?;
            if answer.claim.is_some() {
                claim.set(answer.claim);
                return Ok(());
            }
            draft.set(None);
            on_close.call(());
            loaded.set(Some(Ok(answer.post)));
            Ok(())
        });
    })
}

#[component]
fn ShowClaimBox(
    post: Post,
    open: PostClaim,
    claim: Signal<Option<PostClaim>>,
    attempt: Attempt,
    on_proof: EventHandler<ClaimRequest>,
) -> Element {
    let edit = move |()| {
        claim.set(None);
        spawn_forever(async move {
            wait_for_millis(80).await;
            move_to_field(LARGE_FIELD);
        });
    };
    rsx! {
        ShowCardClaim { post, claim: open, attempt, on_proof, on_edit: edit }
    }
}

#[component]
fn ShowSaveBar(attempt: Attempt, has_words: bool, on_save: EventHandler<()>) -> Element {
    let is_busy = attempt.is_running();
    rsx! {
        div { class: "flex shrink-0 flex-col gap-3 border-t border-border px-5 py-4",
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: is_busy || !has_words, onclick: move |_| on_save.call(()),
                if is_busy { "kilat saves this picture…" } else { "Use this picture" }
            }
        }
    }
}
