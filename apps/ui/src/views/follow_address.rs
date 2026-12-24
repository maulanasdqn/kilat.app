use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::follow_calls::create_tracked_shop;
use crate::route::Route;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::account::confirm_sheet::ShowConfirmSheet;
use crate::views::list_query::ListQuery;

const BUTTON: &str = "min-h-12 w-full cursor-pointer break-words rounded-lg border \
    border-foreground/40 px-5 py-2 text-base font-semibold text-foreground hover:bg-muted \
    disabled:opacity-60 sm:w-auto sm:self-start";

#[derive(Clone)]
struct AddressFollow {
    domain: String,
    toasts: Toasts,
    is_running: Signal<bool>,
    is_reading: Signal<bool>,
    waiting: Signal<Option<String>>,
    on_change: EventHandler<()>,
}

fn start_follow(follow: AddressFollow) {
    save_state(follow.is_running, true);
    spawn_forever(async move {
        let answer = create_tracked_shop(follow.domain.clone()).await;
        let is_here = save_state(follow.is_running, false);
        match answer {
            Ok(answer) if is_here => {
                follow.is_reading.clone().set(answer.is_reading);
                follow.waiting.clone().set(answer.waiting_for.clone());
                if answer.is_reading || answer.waiting_for.is_none() {
                    follow.on_change.call(());
                }
            }
            Ok(_) => {}
            Err(error) => {
                let toasts = follow.toasts;
                toasts.show_error(&error, move || start_follow(follow.clone()));
            }
        }
    });
}

#[component]
pub fn ShowFollowAddress(domain: String, on_change: EventHandler<()>) -> Element {
    let toasts = use_toasts();
    let is_running = use_signal(|| false);
    let mut waiting = use_signal(|| None::<String>);
    let is_reading = use_signal(|| false);
    if is_reading() {
        return rsx! {
            p { role: "status", class: "text-base text-foreground", "kilat reads {domain} now. This can take two minutes" }
            Link { to: Route::Brands { list: ListQuery::default() }, class: "inline-flex min-h-11 items-center self-start text-base font-semibold text-foreground underline underline-offset-4", "See who you follow" }
        };
    }
    let label = format!("Follow {domain}");
    let start = move |_| {
        start_follow(AddressFollow {
            domain: domain.clone(),
            toasts,
            is_running,
            is_reading,
            waiting,
            on_change,
        });
    };
    rsx! {
        button { class: BUTTON, disabled: is_running(), onclick: start, "{label}" }
        if let Some(name) = waiting() {
            ShowConfirmSheet { name, on_close: move |()| { waiting.set(None); on_change.call(()); } }
        }
    }
}
