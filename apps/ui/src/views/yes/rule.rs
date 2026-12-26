use dioxus::prelude::*;

use crate::api::team::Team;
use crate::api::yes_calls::save_yes_rule;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::plan::ShowPlanChoice;

const TITLE: &str = "text-xl font-bold leading-7 text-foreground";
const LINE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";

#[component]
pub fn ShowYesRule(team: Team) -> Element {
    let saved = team.has_owner_yes;
    if !team.is_owner() {
        return rsx! {
            if saved {
                section { class: "flex flex-col gap-1",
                    h2 { class: TITLE, "Before a post goes out" }
                    p { class: LINE, "The owner says yes to each post" }
                }
            }
        };
    }
    if team.people.len() < 2 && team.invites.is_empty() && !saved {
        return rsx! {};
    }
    rsx! { ShowRuleChoice { first: saved } }
}

#[component]
fn ShowRuleChoice(first: bool) -> Element {
    let mut is_on = use_signal(|| first);
    let attempt = use_attempt();
    let toasts = use_toasts();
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
            toasts.show(IconName::CircleCheck, "Saved");
            Ok(())
        });
    });
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { id: "rule-title", class: TITLE, "Who says yes before a post goes out?" }
            div { role: "radiogroup", aria_labelledby: "rule-title", class: "flex flex-col gap-3",
                ShowPlanChoice { group: "yes-rule", label: "You", is_chosen: is_on(), on_choice: move |()| save.call(true),
                    span { class: LINE, "Each post of the others waits for your yes. We email you" }
                }
                ShowPlanChoice { group: "yes-rule", label: "The person who made it", is_chosen: !is_on(), on_choice: move |()| save.call(false),
                    span { class: LINE, "Posts that wait now go out on their day" }
                }
            }
            ShowProblemBox { attempt }
        }
    }
}
