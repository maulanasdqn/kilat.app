use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::session::use_session;
use crate::api::team::send_guest;
use crate::api::team::send_invite;
use crate::api::team::Team;
use crate::browser::move_to_field;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::plan::ShowPlanChoice;
use crate::views::team::words::format_people_limit;

const TITLE: &str = "Invite somebody";
const EMAIL: &str = "team-email";
const TEXT: &str = "text-base leading-6 text-foreground/80";
const LINE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const PERSON_WORK: &str = "For all your brands. They cannot pay, and they cannot change the plan";
const GUEST_WORK: &str = "This person needs no account. Each post of your team waits for one yes. \
    Your own posts do not wait";

fn find_send_label(is_guest: bool) -> &'static str {
    if is_guest {
        "Add this person"
    } else {
        "Send the invite"
    }
}

async fn send_choice(email: String, is_guest: bool) -> Result<String, ApiError> {
    if is_guest {
        send_guest(email.clone()).await?;
        return Ok(format!("{email} gets an email when a post waits for a yes"));
    }
    send_invite(email.clone()).await?;
    Ok(format!("We sent the invite to {email}"))
}

#[component]
pub fn ShowInviteSheet(
    team: Team,
    on_change: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let email = use_signal(String::new);
    let is_guest = use_signal(|| !team.can_add_person());
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let wanted = email.peek().trim().to_string();
            let words = match send_choice(wanted, is_guest()).await {
                Ok(words) => words,
                Err(error) => {
                    move_to_field(EMAIL);
                    return Err(error.into());
                }
            };
            toasts.show(IconName::CircleCheck, words);
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: TITLE, on_close,
            ShowSheetHead { title: TITLE, on_close }
            form { method: "post", class: "flex flex-col gap-4", onsubmit: start,
                ShowWorkChoice { team, is_guest, attempt }
                ShowEmailBox { email, attempt }
                ShowProblemBox { attempt }
                ShowSubmitButton { label: find_send_label(is_guest()), is_running: attempt.is_running() }
            }
        }
    }
}

#[component]
fn ShowWorkChoice(team: Team, is_guest: Signal<bool>, attempt: Attempt) -> Element {
    let can_choose = use_session().can_choose_plan();
    let mut choose = move |wanted: bool| {
        attempt.close_problem();
        is_guest.set(wanted);
    };
    if !team.can_add_guest {
        return rsx! { p { class: TEXT, "{PERSON_WORK}" } };
    }
    if !team.can_add_person() {
        return rsx! {
            p { class: TEXT, "{GUEST_WORK}" }
            if team.is_full() {
                p { class: TEXT,
                    "{format_people_limit(team.max)}. A person who only says yes does not count. "
                    if can_choose {
                        Link { to: Route::Plans {}, class: "font-semibold text-foreground underline underline-offset-4", "See the plans" }
                    }
                }
            }
        };
    }
    rsx! {
        div { role: "radiogroup", aria_label: "What does this person do?", class: "flex flex-col gap-3",
            ShowPlanChoice { group: "team-work", label: "Makes and plans posts", is_chosen: !is_guest(), on_choice: move |()| choose(false),
                span { class: LINE, "{PERSON_WORK}" }
            }
            ShowPlanChoice { group: "team-work", label: "Says yes or no by email", is_chosen: is_guest(), on_choice: move |()| choose(true),
                span { class: LINE, "{GUEST_WORK}" }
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
