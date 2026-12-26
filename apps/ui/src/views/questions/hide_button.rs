use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::delete_quiet;
use crate::api::client::send_quiet;
use crate::browser::move_to_field;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;

pub const LIST_TITLE: &str = "questions-title";

fn load_again(mut version: Signal<u32>) {
    if let Ok(mut count) = version.try_write() {
        *count += 1;
    }
}

fn start_undo(path: String, version: Signal<u32>, toasts: Toasts) {
    spawn_forever(async move {
        match delete_quiet(&path).await {
            Ok(()) => load_again(version),
            Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
        }
    });
}

#[component]
pub fn ShowHideButton(id: String, text: String, version: Signal<u32>) -> Element {
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let hide = move |_| {
        if is_running() {
            return;
        }
        is_running.set(true);
        let path = format!("/questions/{id}/hidden");
        spawn(async move {
            match send_quiet(&path, &()).await {
                Ok(()) => {
                    let undo = move || start_undo(path.clone(), version, toasts);
                    toasts.show_action("Question hidden", ToastAction::build("Undo", undo));
                    move_to_field(LIST_TITLE);
                    load_again(version);
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_running.set(false);
        });
    };
    rsx! {
        button { r#type: "button", class: "inline-flex min-h-11 cursor-pointer items-center self-center px-3 text-base font-semibold text-foreground hover:underline disabled:opacity-60", aria_label: "Hide this question: {text}", disabled: is_running(), onclick: hide, "Hide this question" }
    }
}
