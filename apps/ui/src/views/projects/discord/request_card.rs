use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::discord_calls::remove_request;
use crate::api::discord_calls::restore_request;
use crate::api::discord_calls::DiscordRequest;
use crate::browser::move_to_field;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::projects::discord::requests::LIST_TITLE;
use crate::views::projects::discord::words::format_place;
use crate::views::projects::discord::words::get_server_name;

const BUTTON: &str = "inline-flex h-12 min-w-0 flex-1 cursor-pointer items-center justify-center \
    rounded-lg px-4 text-base font-semibold disabled:opacity-60";
const MAIN_LOOK: &str = "bg-primary text-primary-foreground hover:bg-primary/85";
const LINE_LOOK: &str = "border border-foreground/40 text-foreground hover:bg-background";

fn load_again(mut version: Signal<u32>) {
    if let Ok(mut count) = version.try_write() {
        *count += 1;
    }
}

fn start_undo(id: String, version: Signal<u32>, toasts: Toasts) {
    spawn_forever(async move {
        match restore_request(&id).await {
            Ok(()) => load_again(version),
            Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
        }
    });
}

#[component]
pub fn ShowQuote(request: DiscordRequest) -> Element {
    let is_answered = request.answered_at.is_some();
    let look = if is_answered {
        "text-muted-foreground"
    } else {
        "text-foreground"
    };
    rsx! {
        p { class: "whitespace-pre-line text-base leading-6 [overflow-wrap:anywhere] {look}", "“{request.text}”" }
    }
}

#[component]
pub fn ShowRequestCard(
    request: DiscordRequest,
    project_id: String,
    is_first: bool,
    version: Signal<u32>,
) -> Element {
    let is_answered = request.answered_at.is_some();
    let look = if is_answered {
        "border border-border"
    } else {
        "bg-card"
    };
    let answer_look = if is_first { MAIN_LOOK } else { LINE_LOOK };
    let server = get_server_name(&request).to_string();
    let id = request.id.clone();
    rsx! {
        article { class: "flex flex-col gap-4 rounded-2xl p-5 {look}", aria_label: "{server}",
            div { class: "flex flex-col gap-0.5 [overflow-wrap:anywhere]",
                h2 { class: "text-base font-semibold leading-6 text-foreground", "{server}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{format_place(&request)}" }
            }
            ShowQuote { request: request.clone() }
            if is_answered {
                div { class: "flex flex-wrap items-center gap-x-4",
                    span { class: "flex-1 text-base font-semibold text-foreground", "Answered" }
                    a { href: "{request.link}", target: "_blank", rel: "noopener noreferrer", class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Open in Discord" }
                    ShowDeleteButton { id, server: server.clone(), class: "inline-flex min-h-11 cursor-pointer items-center text-base font-semibold text-foreground hover:underline disabled:opacity-60", version }
                }
            } else {
                div { class: "flex gap-3",
                    Link { to: Route::ProjectAnswer { id: project_id, request: id.clone() }, class: "{BUTTON} {answer_look}", aria_label: "Answer the request from {server}", "Answer" }
                    ShowDeleteButton { id, server: server.clone(), class: "{BUTTON} {LINE_LOOK}", version }
                }
            }
        }
    }
}

#[component]
fn ShowDeleteButton(id: String, server: String, class: String, version: Signal<u32>) -> Element {
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let remove = move |_| {
        if is_running() {
            return;
        }
        is_running.set(true);
        let id = id.clone();
        spawn(async move {
            match remove_request(&id).await {
                Ok(()) => {
                    let undo = move || start_undo(id.clone(), version, toasts);
                    toasts.show_action("Request deleted", ToastAction::build("Undo", undo));
                    move_to_field(LIST_TITLE);
                    load_again(version);
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_running.set(false);
        });
    };
    rsx! {
        button { r#type: "button", class, aria_label: "Delete the request from {server}", disabled: is_running(), onclick: remove, "Delete" }
    }
}
