use dioxus::prelude::*;

use crate::api::blog_calls::save_blog_password;
use crate::api::blog_calls::BlogPassword;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::blog::find_page_after;

const STEPS: [&str; 3] = [
    "In WordPress, open Users, and then Profile",
    "Under Application Passwords, type kilat and tap Add",
    "Copy the password that WordPress shows, and paste it here",
];

#[component]
pub fn ShowPasswordForm(
    address: Signal<String>,
    post: String,
    on_back: EventHandler<()>,
) -> Element {
    let user = use_signal(String::new);
    let password = use_signal(String::new);
    let attempt = use_attempt();
    let toasts = use_toasts();
    let pages = navigator();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let next = find_page_after(&post);
        let login = BlogPassword {
            address: address(),
            user: user(),
            password: password(),
        };
        attempt.start(async move {
            save_blog_password(&login).await?;
            toasts.show(IconName::CircleCheck, "WordPress is connected");
            pages.replace(next);
            Ok(())
        });
    };
    rsx! {
        ShowPasswordSteps {}
        form { class: "flex flex-col gap-4", onsubmit: save,
            ShowTextField { id: "address", label: "Address of your site", value: address, input_mode: "url" }
            ShowTextField { id: "user", label: "Your WordPress user name", value: user }
            ShowTextField { id: "app-password", label: "The app password", value: password }
            ShowProblemBox { attempt }
            ShowSubmitButton { label: "Connect", is_running: attempt.is_running() }
        }
        button { r#type: "button", class: TEXT_LINK, onclick: move |_| on_back.call(()), "Go back" }
    }
}

#[component]
fn ShowPasswordSteps() -> Element {
    rsx! {
        ol { class: "flex list-decimal flex-col gap-1 pl-5 text-base leading-6 text-foreground/80",
            for step in STEPS {
                li { key: "{step}", "{step}" }
            }
        }
    }
}
