use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::carousel_calls::save_cards;
use crate::api::carousel_types::Card;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::Attempt;
use crate::views::account::frame::TEXT_LINK;
use crate::views::carousel::card_sheet::CardDraft;
use crate::views::carousel::card_words::remove_card;
use crate::views::create::LoadedPost;

fn start_undo((id, cards): (String, Vec<Card>), loaded: LoadedPost, toasts: Toasts) {
    spawn_forever(async move {
        match save_cards(&id, (&cards, None)).await {
            Ok(answer) => {
                save_state(loaded, Some(Ok(answer.post)));
            }
            Err(error) => {
                let retry = move || start_undo((id.clone(), cards.clone()), loaded, toasts);
                toasts.show_error(&error, retry);
            }
        }
    });
}

#[component]
pub fn ShowRemoveButton(
    id: String,
    cards: Vec<Card>,
    place: usize,
    attempt: Attempt,
    draft: CardDraft,
    loaded: LoadedPost,
    on_close: EventHandler<()>,
) -> Element {
    let toasts = use_toasts();
    let remove = move |()| {
        let Some(fewer) = remove_card(&cards, place) else {
            return;
        };
        let (id, cards) = (id.clone(), cards.clone());
        attempt.start(async move {
            let answer = save_cards(&id, (&fewer, None)).await?;
            draft.set(None);
            let undo = move || start_undo((id.clone(), cards.clone()), loaded, toasts);
            toasts.show_action("Picture removed", ToastAction::build("Undo", undo));
            on_close.call(());
            loaded.set(Some(Ok(answer.post)));
            Ok(())
        });
    };
    rsx! {
        ShowLongPress { label: "Remove this picture", class: "{TEXT_LINK} w-fit self-start rounded-md px-3", disabled: attempt.is_running(), on_done: remove }
    }
}
