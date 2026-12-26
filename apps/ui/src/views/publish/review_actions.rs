use dioxus::prelude::*;

use crate::api::plan_calls::save_reviewed_plan;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::api::session::use_session;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::can_change_picture;
use crate::views::create::find_late_price;
use crate::views::create::use_price_turn;
use crate::views::create::PriceTurn;
use crate::views::create::ShowPictureSheet;
use crate::views::create::ShowPriceButton;
use crate::views::create::ShowReviewChange;
use crate::views::publish::choice_sheet::ShowChoiceSheet;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::review_turn::ReviewStep;
use crate::views::publish::review_words::is_picture_open;
use crate::views::publish::review_words::PlanChoice;
use crate::views::yes::find_plan_label;

#[component]
pub fn ShowReviewActions(
    post: Post,
    choice: Signal<PlanChoice>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
    on_step: EventHandler<ReviewStep>,
    on_reload: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let price = use_price_turn(&post, on_change);
    let mut is_open = use_signal(|| false);
    let is_busy = post.state == PostState::Writing || attempt.is_running();
    let line = choice.read().format_line();
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            ShowProblemBox { attempt: price.attempt }
            div { class: "flex items-center justify-between gap-4",
                p { class: "min-w-0 break-words text-base font-semibold leading-6 text-foreground", "{line}" }
                button { r#type: "button", class: "min-h-11 shrink-0 cursor-pointer text-base font-semibold text-muted-foreground hover:text-foreground hover:underline", aria_label: "Change the place or the time", onclick: move |_| is_open.set(true), "Change" }
            }
            ShowMainPart {
                div { class: "grid grid-cols-2 gap-3",
                    ShowReviewChange { post: post.clone(), attempt, class: SECOND, on_change }
                    ShowMainAction { post, choice, attempt, price, is_busy, on_change, on_check, on_step, on_reload }
                }
            }
        }
        if is_open() {
            ShowChoiceSheet { choice, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowMainAction(
    post: Post,
    choice: Signal<PlanChoice>,
    attempt: Attempt,
    price: PriceTurn,
    is_busy: bool,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
    on_step: EventHandler<ReviewStep>,
    on_reload: EventHandler<()>,
) -> Element {
    if post.state == PostState::Writing {
        return rsx! {
            button { r#type: "button", class: MAIN, disabled: true, "Changing…" }
        };
    }
    if let Some(problem) = find_plan_problem(&post) {
        return rsx! {
            button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| on_check.call(()), "{problem}" }
        };
    }
    if post.is_price_old && !is_busy {
        return rsx! {
            ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN }
        };
    }
    if can_change_picture(&post) && is_picture_open(&post, &choice.read().places) {
        return rsx! {
            ShowAddPicture { post, is_busy, on_change }
        };
    }
    rsx! {
        ShowPlanButton { post, choice, attempt, is_busy, on_change, on_step, on_reload }
    }
}

#[component]
fn ShowAddPicture(post: Post, is_busy: bool, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| is_open.set(true), "Add a picture" }
        if is_open() {
            ShowPictureSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowPlanButton(
    post: Post,
    choice: Signal<PlanChoice>,
    attempt: Attempt,
    is_busy: bool,
    on_change: EventHandler<Post>,
    on_step: EventHandler<ReviewStep>,
    on_reload: EventHandler<()>,
) -> Element {
    let label = find_plan_label(use_session().must_get_yes());
    let save = move |_| {
        if let Some(late) = find_late_price(&post) {
            return on_change.call(late);
        }
        let (post, chosen) = (post.clone(), choice());
        attempt.start(async move {
            let next = save_reviewed_plan(&post, &chosen.places, &chosen.build_time()).await;
            if next.is_err() {
                on_reload.call(());
            }
            on_step.call(ReviewStep::Planned(next?, chosen.format_line()));
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: MAIN, disabled: is_busy, onclick: save, "{label}" }
    }
}
