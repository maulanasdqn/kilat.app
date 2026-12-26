use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::team::Team;
use crate::api::yes_calls::load_asked;
use crate::api::yes_calls::save_yes_rule;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::plan::ShowPlanChoice;
use crate::views::yes::words::format_planned_asks;
use crate::views::yes::words::format_team_rule;
use crate::views::yes::words::format_yes_people;

const TITLE: &str = "text-xl font-bold leading-7 text-foreground";
const LINE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";

#[component]
pub fn ShowYesRule(team: Team) -> Element {
    let saved = team.has_owner_yes;
    let guests = team.list_guest_mails();
    if !team.is_owner() {
        return rsx! {
            if saved {
                section { class: "flex flex-col gap-1",
                    h2 { class: TITLE, "Before a post goes out" }
                    p { class: "{LINE} [overflow-wrap:anywhere]", "{format_team_rule(&guests)}" }
                }
            }
        };
    }
    if team.people.len() < 2 && team.invites.is_empty() && guests.is_empty() && !saved {
        return rsx! {};
    }
    rsx! { ShowRuleChoice { key: "{saved}", first: saved, guests } }
}

fn find_wait_line(guests: &[String]) -> &'static str {
    if guests.is_empty() {
        "Each post of the others waits for your yes. We email you"
    } else {
        "Each post of the others waits for one yes. We email all of you"
    }
}

#[component]
fn ShowRuleChoice(first: bool, guests: Vec<String>) -> Element {
    let mut is_on = use_signal(|| first);
    let attempt = use_attempt();
    let toasts = use_toasts();
    let mut has_asks = use_signal(|| first);
    let save = use_callback(move |wanted: bool| {
        if attempt.is_running() || is_on() == wanted {
            return;
        }
        is_on.set(wanted);
        attempt.start(async move {
            let answer = save_yes_rule(wanted).await;
            if answer.is_err() {
                is_on.set(!wanted);
            }
            answer?;
            has_asks.set(wanted);
            toasts.show(IconName::CircleCheck, "Saved");
            Ok(())
        });
    });
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { id: "rule-title", class: TITLE, "Who says yes before a post goes out?" }
            div { role: "radiogroup", aria_labelledby: "rule-title", class: "flex flex-col gap-3",
                ShowPlanChoice { group: "yes-rule", label: format_yes_people(&guests), is_chosen: is_on(), on_choice: move |()| save.call(true),
                    span { class: LINE, "{find_wait_line(&guests)}" }
                }
                ShowPlanChoice { group: "yes-rule", label: "The person who made it", is_chosen: !is_on(), on_choice: move |()| save.call(false),
                    span { class: LINE, "Posts that wait now go out on their day" }
                }
            }
            ShowProblemBox { attempt }
            if has_asks() {
                ShowPlannedAsks {}
            }
        }
    }
}

#[component]
fn ShowPlannedAsks() -> Element {
    let asked = use_api(load_asked);
    let count = match &*asked.read() {
        Some(Ok(found)) => found.posts.len(),
        _ => 0,
    };
    rsx! {
        if count > 0 {
            div { role: "status", class: "flex flex-wrap items-center justify-between gap-x-4",
                p { class: "text-base leading-6 text-foreground", "{format_planned_asks(count)}" }
                Link { to: Route::AskedPosts {}, class: "{TEXT_LINK} w-fit", "Read them" }
            }
        }
    }
}
