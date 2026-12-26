use dioxus::prelude::*;

use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::phone::choice::PhoneChoice;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

const STEPS: [(IconName, &str, &str); 3] = [
    (
        IconName::Share,
        "1. Tap Share in Safari",
        "In the bar, or under the three dots",
    ),
    (
        IconName::SquarePlus,
        "2. Tap Add to Home Screen",
        "Then tap Add",
    ),
    (
        IconName::Zap,
        "3. Open kilat from there",
        "Log in one time, then turn on reminders",
    ),
];

#[component]
pub fn ShowInstallSteps(post: String, phone: PhoneChoice, has_mail: bool) -> Element {
    let pages = navigator();
    let (back, label) = if post.is_empty() {
        (Route::Settings {}, "Settings")
    } else {
        (Route::Planned { id: post }, "Your post")
    };
    let end = back.clone();
    let stop = move |_| {
        phone.hide();
        pages.replace(end.clone());
    };
    rsx! {
        ShowBackLink { to: back, label }
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "Put kilat on your iPhone" }
            p { class: "text-base leading-6 text-muted-foreground", "An iPhone shows reminders only from your Home Screen. You do this one time" }
        }
        ShowStepList {}
        ShowActionBar {
            button { r#type: "button", class: SECOND, onclick: stop,
                if has_mail { "No, an email is enough" } else { "Not now" }
            }
        }
    }
}

#[component]
fn ShowStepList() -> Element {
    rsx! {
        ol { class: "flex flex-col gap-5",
            for (icon, title, text) in STEPS {
                li { key: "{title}", class: "flex items-center gap-4",
                    if icon == IconName::Zap {
                        div { class: "flex size-12 shrink-0 items-center justify-center rounded-lg bg-black text-bolt", ShowIcon { name: icon, class: "size-6 fill-current" } }
                    } else {
                        div { class: "flex size-12 shrink-0 items-center justify-center rounded-lg bg-muted text-foreground", ShowIcon { name: icon, class: "size-5" } }
                    }
                    div { class: "min-w-0 flex-1",
                        p { class: "text-lg font-semibold leading-6 text-foreground", "{title}" }
                        p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{text}" }
                    }
                }
            }
        }
    }
}
