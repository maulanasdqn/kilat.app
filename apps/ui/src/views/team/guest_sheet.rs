use dioxus::prelude::*;

use crate::api::team::delete_guest;
use crate::api::team::YesGuest;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;

const TEXT: &str = "text-base leading-6 text-foreground/80 [overflow-wrap:anywhere]";
const STOPPED: &str =
    "They stopped these emails. They can start them again with the link in their last email";
const END: &str = "The links in their emails stop at once. Posts that wait stay here for your yes";

#[component]
pub fn ShowGuestSheet(
    guest: YesGuest,
    on_change: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let YesGuest {
        id,
        email,
        is_stopped,
    } = guest;
    let title = format!("Remove {email}?");
    let start = move |_| {
        let (id, email) = (id.clone(), email.clone());
        attempt.start(async move {
            delete_guest(&id).await?;
            let words = format!("{email} cannot say yes now");
            toasts.show(IconName::CircleCheck, words);
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title, on_close }
            if is_stopped {
                p { class: TEXT, "{STOPPED}" }
            }
            p { class: TEXT, "{END}" }
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "Remove this person" }
        }
    }
}
