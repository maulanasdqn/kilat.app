use dioxus::prelude::*;

use crate::api::discord_calls::delete_discord;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const QUESTION: &str = "Disconnect Discord?";

#[component]
pub fn ShowDisconnect(on_change: EventHandler<()>) -> Element {
    let mut is_open = use_signal(|| false);
    let attempt = use_attempt();
    let remove = move |_| {
        attempt.start(async move {
            delete_discord().await?;
            is_open.set(false);
            on_change.call(());
            Ok(())
        });
    };
    let on_close = move |()| is_open.set(false);
    rsx! {
        button { r#type: "button", class: "inline-flex min-h-11 w-fit cursor-pointer items-center text-base font-semibold text-foreground hover:underline", aria_haspopup: "dialog", onclick: move |_| is_open.set(true), "Disconnect Discord" }
        if is_open() {
            ShowSheet { label: QUESTION, place: SheetPlace::Front, on_close,
                ShowSheetHead { title: QUESTION, on_close }
                p { class: "text-base leading-6 text-foreground/85", "kilat deletes all requests that you saved. \"Add to kilat\" then saves nothing" }
                ShowProblemBox { attempt }
                button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: remove, "Disconnect and delete" }
                button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: move |_| is_open.set(false), "Stay connected" }
            }
        }
    }
}
