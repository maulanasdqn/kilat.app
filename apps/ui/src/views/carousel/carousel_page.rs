use dioxus::prelude::*;

use crate::api::carousel_calls::create_new_look;
use crate::api::carousel_calls::save_carousel_use;
use crate::api::carousel_types::Carousel;
use crate::api::post_types::Post;
use crate::api::session::use_session;
use crate::browser::move_to_title;
use crate::browser::scroll_to_element;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::carousel::card_row::ShowCardRow;
use crate::views::carousel::card_sheet::CardDraft;
use crate::views::carousel::card_sheet::ShowCardSheet;
use crate::views::carousel::offer::LINE;
use crate::views::create::can_change_picture;
use crate::views::create::use_price_turn;
use crate::views::create::LoadedPost;
use crate::views::create::ShowDeletePost;
use crate::views::create::ShowOpenClaim;
use crate::views::create::ShowPostActions;
use crate::views::create::ShowPostCard;
use crate::views::create::ShowWaitingActions;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::format_plan_line;
use crate::views::publish::ShowDeviceWords;
use crate::views::yes::ShowOwnerNote;

const TOP: &str = "carousel-top";
const TITLE: &str = "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground";
const LINE_TEXT: &str = "text-base leading-6 text-muted-foreground";

fn use_title_move(is_writing: bool) {
    let mut had_writing = use_signal(|| false);
    use_effect(use_reactive!(|is_writing| {
        if is_writing || *had_writing.peek() {
            scroll_to_element(TOP);
            move_to_title();
        }
        had_writing.set(is_writing);
    }));
}

#[component]
pub fn ShowCarouselPage(
    post: Post,
    loaded: LoadedPost,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let is_late = use_signal(|| false);
    let is_writing = post.find_carousel().is_some_and(Carousel::is_writing);
    use_title_move(is_writing);
    let Some(carousel) = post.find_carousel().cloned() else {
        return rsx! {};
    };
    let state = match (is_writing, is_late()) {
        (true, _) => "",
        (false, true) => "kilat saves your words…",
        _ => "Saved",
    };
    rsx! {
        div { id: TOP, class: "flex items-center justify-between",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            p { role: "status", class: "text-[0.9375rem] text-muted-foreground", "{state}" }
        }
        ShowBrandLine {}
        if is_writing {
            div { role: "status", class: "flex flex-col gap-2",
                h1 { class: TITLE, "kilat makes your carousel" }
                p { class: LINE_TEXT, "This can take a minute. You can leave this page, and your post waits in Create" }
            }
            ShowLoadingRows {}
        } else {
            ShowCards { post, carousel, loaded, is_open, is_late, on_change, on_check }
        }
    }
}

#[component]
fn ShowCards(
    post: Post,
    carousel: Carousel,
    loaded: LoadedPost,
    is_open: Signal<bool>,
    is_late: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let mut place = use_signal(|| None::<usize>);
    let draft: CardDraft = use_signal(|| None);
    let is_waiting = use_session().is_brand_waiting();
    let can_change = can_change_picture(&post) && !is_waiting;
    let count = carousel.cards.len();
    let line = format_plan_line(&post);
    let line = line.or_else(|| can_change.then(|| "Tap a picture to change it".to_string()));
    let open = use_callback(move |chosen| place.set(Some(chosen)));
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "Your carousel" }
            if let Some(line) = line {
                p { class: LINE_TEXT, ShowDeviceWords { text: line } }
            }
        }
        ShowOwnerNote { post: post.clone(), on_change }
        ShowCardRow { post: post.clone(), on_open: can_change.then(|| EventHandler::new(move |place| open.call(place))) }
        section { class: "flex flex-col gap-3",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "Words under the pictures" }
            ShowPostCard { post: post.clone(), has_picture: false, is_waiting, is_locked: false, is_open, is_late, on_change }
        }
        if !is_open() {
            ShowCardActions { post: post.clone(), can_change, is_waiting, draft, is_open, on_change, on_check }
        }
        if let Some(chosen) = place().filter(|chosen| *chosen < count) {
            for shown in [chosen] {
                ShowCardSheet { key: "{shown}", post: post.clone(), carousel: carousel.clone(), place: shown, draft, loaded, on_close: move |()| place.set(None) }
            }
        }
    }
}

#[component]
fn ShowCardActions(
    post: Post,
    can_change: bool,
    is_waiting: bool,
    draft: CardDraft,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let price = use_price_turn(&post, on_change);
    rsx! {
        if !is_waiting {
            ShowLookButtons { id: post.id.clone(), can_change, attempt, draft, is_open, on_change }
        }
        ShowProblemBox { attempt }
        ShowProblemBox { attempt: price.attempt }
        if !is_waiting {
            ShowOpenClaim { post: post.clone() }
        }
        div { class: "lg:hidden", ShowDeletePost { id: post.id.clone() } }
        if is_waiting {
            ShowWaitingActions { post, video: None }
        } else {
            ShowPostActions { post, video: None, attempt, price, on_change, on_check }
        }
    }
}

#[component]
fn ShowLookButtons(
    id: String,
    can_change: bool,
    attempt: Attempt,
    draft: CardDraft,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
) -> Element {
    let other = id.clone();
    let start_look = move |_| {
        let id = id.clone();
        attempt.start(async move {
            let changed = create_new_look(&id).await?;
            draft.set(None);
            on_change.call(changed);
            Ok(())
        });
    };
    let use_one = move |_| {
        let id = other.clone();
        attempt.start(async move {
            on_change.call(save_carousel_use(&id, false).await?);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex gap-3",
                if can_change {
                    button { r#type: "button", class: LINE, disabled: attempt.is_running(), onclick: start_look, "New look" }
                }
                button { r#type: "button", class: LINE, disabled: attempt.is_running(), onclick: move |_| is_open.set(true), "Change the words" }
            }
            if can_change {
                button { r#type: "button", class: "{TEXT_LINK} w-fit self-center", disabled: attempt.is_running(), onclick: use_one, "Use one picture instead" }
            }
        }
    }
}
