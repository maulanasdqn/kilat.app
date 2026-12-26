use dioxus::prelude::*;

use crate::api::team::send_invite;
use crate::browser::move_to_field;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;

const TITLE: &str = "Invite somebody";
const EMAIL: &str = "team-email";

#[component]
pub fn ShowInviteSheet(on_change: EventHandler<()>, on_close: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let email = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let wanted = email.peek().trim().to_string();
            if let Err(error) = send_invite(wanted.clone()).await {
                move_to_field(EMAIL);
                return Err(error.into());
            }
            toasts.show(
                IconName::CircleCheck,
                format!("We sent the invite to {wanted}"),
            );
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: TITLE, on_close,
            ShowSheetHead { title: TITLE, on_close }
            p { class: "text-base leading-6 text-foreground/80", "This person makes and plans posts for all your brands. They cannot pay, and they cannot change the plan" }
            form { method: "post", class: "flex flex-col gap-4", onsubmit: start,
                ShowEmailBox { email, attempt }
                ShowProblemBox { attempt }
                ShowSubmitButton { label: "Send the invite", is_running: attempt.is_running() }
            }
        }
    }
}

#[component]
fn ShowEmailBox(email: Signal<String>, attempt: Attempt) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: EMAIL, class: "text-base font-semibold text-foreground", "Their email" }
            input {
                id: EMAIL,
                name: EMAIL,
                r#type: "email",
                autocomplete: "off",
                autocapitalize: "none",
                required: true,
                class: FIELD,
                value: "{email}",
                oninput: move |event| {
                    attempt.close_problem();
                    email.set(event.value());
                },
            }
        }
    }
}
