use dioxus::prelude::*;

use crate::browser_phone::PhoneState;
use crate::route::Route;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::switch::ShowSwitch;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::phone::choice::use_phone;
use crate::views::phone::parts::ShowBlockedNote;

const LABEL: &str = "When it is time to post";

#[component]
pub fn ShowPhoneCard() -> Element {
    let phone = use_phone();
    let look = phone.read_look();
    let state = look.map_or(PhoneState::Closed, |look| look.state);
    if state == PhoneState::Closed {
        return rsx! {};
    }
    let on_toggle = move |is_on| {
        if is_on {
            phone.start();
        } else {
            phone.stop();
        }
    };
    rsx! {
        ShowCard {
            ShowPhoneHead {}
            ShowCardContent { class: "space-y-2",
                match state {
                    PhoneState::Install => rsx! {
                        p { class: "text-sm text-muted-foreground", "An iPhone shows reminders only from your Home Screen" }
                        Link { to: Route::Reminders { post: String::new() }, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Put kilat on your iPhone" }
                    },
                    PhoneState::Blocked => rsx! { ShowBlockedNote {} },
                    state => rsx! {
                        div { class: "flex min-h-11 items-center justify-between gap-4",
                            span { class: "text-base text-foreground", "{LABEL}" }
                            ShowSwitch { label: LABEL, is_on: state == PhoneState::On, on_toggle }
                        }
                    },
                }
                ShowProblemBox { attempt: phone.attempt }
            }
        }
    }
}

#[component]
fn ShowPhoneHead() -> Element {
    rsx! {
        ShowCardHeader {
            div { class: "flex items-center gap-2",
                div { class: "text-muted-foreground", ShowIcon { name: IconName::Clock } }
                h3 { class: "font-semibold", "Reminders on this phone" }
            }
        }
    }
}
