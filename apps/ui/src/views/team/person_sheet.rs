use dioxus::prelude::*;

use crate::api::team::delete_invite;
use crate::api::team::remove_person;
use crate::api::team::send_invite;
use crate::api::team::TeamInvite;
use crate::api::team::TeamPerson;
use crate::browser::open_address;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::team::words::build_end_words;

const TEXT: &str = "text-base leading-6 text-foreground/80 [overflow-wrap:anywhere]";
const HOME: &str = "/";

#[component]
pub fn ShowPersonSheet(
    person: TeamPerson,
    on_change: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let TeamPerson {
        id, email, is_you, ..
    } = person;
    let [title, detail, label] = build_end_words(&email, is_you);
    let start = move |_| {
        let (id, email) = (id.clone(), email.clone());
        attempt.start(async move {
            remove_person(&id).await?;
            if is_you {
                open_address(HOME);
                return Ok(());
            }
            toasts.show(
                IconName::CircleCheck,
                format!("{email} is not in your team now"),
            );
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title, on_close }
            p { class: TEXT, "{detail}" }
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "{label}" }
        }
    }
}

#[component]
pub fn ShowOpenInvite(
    invite: TeamInvite,
    on_change: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let TeamInvite { id, email } = invite;
    let title = format!("The invite for {email}");
    let send_again = move |_| {
        let email = email.clone();
        attempt.start(async move {
            send_invite(email.clone()).await?;
            let words = format!("We sent a new invite to {email}");
            toasts.show(IconName::CircleCheck, words);
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    let stop = move |_| {
        let id = id.clone();
        attempt.start(async move {
            delete_invite(&id).await?;
            toasts.show(IconName::CircleCheck, "The link does not work now");
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title, on_close }
            p { class: TEXT, "The link works for 7 days. No email? Ask them to look in spam" }
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: send_again, "Send it again" }
            button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: stop, "Stop the invite" }
        }
    }
}
