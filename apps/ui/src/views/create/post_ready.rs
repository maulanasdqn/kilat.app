use dioxus::prelude::*;

use crate::api::post_calls::save_used;
use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::browser::copy_to_clipboard;
use crate::browser::save_image_file;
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
use crate::views::create::editor::ShowPostCard;
use crate::views::create::post_words::format_claim_count;
use crate::views::create::post_words::format_used_day;

const MAIN: &str = "h-14 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold \
    text-primary-foreground hover:bg-primary/85 disabled:cursor-not-allowed disabled:opacity-60";

#[component]
pub fn ShowReadyPost(
    post: Post,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let is_open = use_signal(|| false);
    let is_writing = post.state == PostState::Writing;
    let used_day = format_used_day(&post);
    rsx! {
        div { class: "flex items-center justify-between",
            ShowBackLink { to: Route::Create {}, label: "Create" }
            p { role: "status", class: "text-[15px] text-muted-foreground", if is_writing { "kilat changes the words…" } else { "Saved" } }
        }
        div { class: "flex flex-col gap-1",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "Your post" }
            p { class: "text-base leading-6 text-muted-foreground", if let Some(day) = used_day { "{day}" } else { "Tap the words to change them" } }
        }
        if let Some(problem) = post.problem.clone() {
            p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
        }
        ShowPostCard { post: post.clone(), is_locked: is_writing, is_open, on_change }
        if !is_open() {
            ShowChangeChips { post: post.clone(), attempt, on_change }
            ShowProblemBox { attempt }
            if let Some(claim) = post.claims.first() {
                div { class: "flex flex-col gap-1 rounded-lg border border-warning p-4",
                    p { class: "text-base font-semibold leading-6 text-warning", "Your shop does not say this" }
                    p { class: "break-words text-base leading-6 text-foreground", "{claim.sentence}" }
                }
            }
            ShowPostActions { post, attempt, on_change, on_check }
        }
    }
}

#[component]
fn ShowPostActions(
    post: Post,
    attempt: Attempt,
    on_change: EventHandler<Post>,
    on_check: EventHandler<()>,
) -> Element {
    let toasts = use_toasts();
    let is_busy = post.state == PostState::Writing || attempt.is_running();
    let claims = post.claims.len();
    let used = post.clone();
    let use_words = move |_| {
        copy_to_clipboard(&used.words.build_text());
        let key = used.product.image_key.as_deref();
        let text = if let Some(key) = key {
            save_image_file(key);
            "The words are copied. The picture is in your downloads"
        } else {
            "The words are copied"
        };
        let id = used.id.clone();
        attempt.start(async move {
            on_change.call(save_used(&id).await?);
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
            } else {
                button { r#type: "button", class: MAIN, disabled: is_busy, onclick: use_words, "Use this post" }
            }
            if post.changes_left > 0 {
                button { r#type: "button", class: TEXT_LINK, disabled: is_busy, onclick: move |_| start_post_change((attempt, on_change), &again.id, (PostChange::Again, None)), "Write it again" }
            }
        }
    }
}
