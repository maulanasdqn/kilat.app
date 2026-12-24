use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::post_calls::save_used;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::browser::copy_to_clipboard;
use crate::browser::save_image_file;
use crate::browser::send_shared_post;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::changes::start_post_change;
use crate::views::create::changes::ShowChangeChips;
use crate::views::create::claim_text::build_card_title;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::editor::ShowPostCard;
use crate::views::create::post_wish::use_wish_end;
use crate::views::create::post_words::format_claim_count;
use crate::views::create::post_words::format_used_day;
use crate::views::create::price_read::use_price_turn;
use crate::views::create::price_read::PriceTurn;
use crate::views::create::price_read::ShowPriceButton;

const CLOSED_SHEET: &str = "closed";
const MAIN: &str = "h-14 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold \
    text-primary-foreground hover:bg-primary/85 disabled:cursor-not-allowed disabled:opacity-60";

#[component]
pub fn ShowReadyPost(
    post: Post,
    is_open: Signal<bool>,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let is_late = use_signal(|| false);
    let is_writing = post.state == PostState::Writing;
    use_wish_end(&post);
    let price = use_price_turn(&post, on_change);
    let state = match (is_writing, is_late()) {
        (true, _) => "kilat changes the words…",
        (false, true) => "kilat saves your words…",
        _ => "Saved",
    };
    let used_day = format_used_day(&post);
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            p { role: "status", class: "text-[0.9375rem] text-muted-foreground", "{state}" }
        }
        div { class: "flex flex-col gap-1",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "Your post" }
            p { class: "text-base leading-6 text-muted-foreground", if let Some(day) = used_day { "{day}" } else { "Tap the words to change them" } }
        }
        if let Some(problem) = post.problem.clone() {
            p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
        }
        ShowPostCard { post: post.clone(), is_locked: is_writing, is_open, is_late, on_change }
        if !is_open() {
            ShowChangeChips { post: post.clone(), attempt, on_change }
            ShowProblemBox { attempt }
            ShowProblemBox { attempt: price.attempt }
            if let Some(claim) = post.claims.first() {
                div { class: "flex flex-col gap-1 rounded-lg border border-warning p-4",
                    p { class: "text-base font-semibold leading-6 text-warning", "{build_card_title(&post, claim)}" }
                    p { class: "break-words text-base leading-6 text-foreground", "{claim.sentence}" }
                }
            }
            if !is_writing {
                ShowDeletePost { id: post.id.clone() }
            }
            ShowPostActions { post, attempt, price, on_change, on_check }
        }
    }
}

async fn send_post_out(post: Post) -> Result<(Post, &'static str), ApiError> {
    let key = post.product.image_key.as_deref();
    let answer = send_shared_post(&post.words.build_text(), key).await;
    let text = match (answer.as_str(), key) {
        ("", Some(key)) => {
            save_image_file(key);
            "The words are copied. The picture is in your downloads"
        }
        _ => "The words are copied",
    };
    if answer == CLOSED_SHEET {
        return Ok((post, text));
    }
    Ok((save_used(&post.id).await?, text))
}

#[component]
fn ShowPostActions(
    post: Post,
    attempt: Attempt,
    price: PriceTurn,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let toasts = use_toasts();
    let is_busy = post.state == PostState::Writing || attempt.is_running();
    let claims = post.claims.len();
    let used = post.clone();
    let use_words = move |_| {
        let used = used.clone();
        copy_to_clipboard(&used.words.build_text());
        attempt.start(async move {
            let (changed, text) = send_post_out(used).await?;
            on_change.call(changed);
            toasts.show(IconName::CircleCheck, text);
            Ok(())
        });
    };
    let check = if claims == 1 {
        "Check one sentence".to_string()
    } else {
        format!("Check {claims} sentences")
    };
    let again = post.clone();
    rsx! {
        div { class: "sticky bottom-0 z-20 -mx-4 flex flex-col gap-1 border-t border-border bg-background px-4 pb-3 pt-3 sm:mx-0 sm:px-0",
            if claims > 0 {
                button { r#type: "button", class: MAIN, disabled: is_busy, aria_label: "{check}. {format_claim_count(claims)}", onclick: move |_| on_check.call(()), "{check}" }
            } else if post.is_price_old && !is_busy {
                ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN }
            } else {
                button { r#type: "button", class: MAIN, disabled: is_busy, onclick: use_words, "Use this post" }
            }
            if post.changes_left > 0 {
                button { r#type: "button", class: TEXT_LINK, disabled: is_busy, onclick: move |_| start_post_change((attempt, on_change), &again.id, (PostChange::Again, None)), "Write it again" }
            }
        }
    }
}
