use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::team::Team;
use crate::api::yes_calls::load_asked;
use crate::api::yes_calls::save_yes_rule;
use crate::api::yes_calls::AskedList;
use crate::api::yes_calls::YesRule;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::plan::ShowPlanChoice;
use crate::views::yes::rule_words::format_guests;
use crate::views::yes::rule_words::format_planned_asks;
use crate::views::yes::rule_words::format_team_rule;
use crate::views::yes::rule_words::list_rule_choices;
use crate::views::yes::rule_words::RuleChoice;
use crate::views::yes::LINK;

const TITLE: &str = "text-xl font-bold leading-7 text-foreground";
const LINE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";

#[component]
pub fn ShowYesRule(team: Team) -> Element {
    let guests = team.list_guest_mails();
    if !team.is_owner() {
        return rsx! {
            if let Some(line) = format_team_rule(team.yes_rule, &guests) {
                section { class: "flex flex-col gap-1",
                    h2 { class: TITLE, "Before a post goes out" }
                    p { class: "{LINE} [overflow-wrap:anywhere]", "{line}" }
                }
            }
        };
    }
    let choices = list_rule_choices(team.has_editor(), &guests);
    let has_saved = |choice: &RuleChoice| choice.rule == team.yes_rule;
    let first = if choices.iter().any(has_saved) {
        team.yes_rule
    } else {
        YesRule::Nobody
    };
    if choices.len() < 2 {
        return rsx! {};
    }
    let rows = [(guests.len(), choices)];
    rsx! {
        for (count, choices) in rows {
            ShowRuleChoice { key: "{first:?}{count}", first, choices }
        }
    }
}

#[component]
fn ShowRuleChoice(first: YesRule, choices: Vec<RuleChoice>) -> Element {
    let mut chosen = use_signal(|| first);
    let mut saved = use_signal(|| first);
    let attempt = use_attempt();
    let toasts = use_toasts();
    let session = use_session();
    let save = use_callback(move |wanted: YesRule| {
        if attempt.is_running() || chosen() == wanted {
            return;
        }
        chosen.set(wanted);
        attempt.start(async move {
            let answer = save_yes_rule(wanted).await;
            if answer.is_err() {
                chosen.set(saved());
            }
            answer?;
            saved.set(wanted);
            toasts.show(IconName::CircleCheck, "Saved");
            session.refresh().await;
            Ok(())
        });
    });
    let open = Some(saved()).filter(|rule| *rule != YesRule::Nobody);
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { id: "rule-title", class: TITLE, "Who says yes before a post goes out?" }
            ShowChoices { choices, chosen: chosen(), on_choice: save }
            ShowProblemBox { attempt }
            for rule in open {
                ShowPlannedAsks { key: "{rule:?}" }
            }
        }
    }
}

#[component]
fn ShowChoices(
    choices: Vec<RuleChoice>,
    chosen: YesRule,
    on_choice: EventHandler<YesRule>,
) -> Element {
    rsx! {
        div { role: "radiogroup", aria_labelledby: "rule-title", class: "flex flex-col gap-3",
            for RuleChoice { rule, label, line } in choices {
                ShowPlanChoice { key: "{rule:?}", group: "yes-rule", label, is_chosen: chosen == rule, on_choice: move |()| on_choice.call(rule),
                    span { class: LINE, "{line}" }
                }
            }
        }
    }
}

fn format_asks(found: &AskedList) -> Option<String> {
    let count = found.posts.len();
    let guests = format_guests(&found.guests).replace("One of", "one of");
    let reader = (found.rule == YesRule::Guest).then_some(guests.as_str());
    (count > 0).then(|| format_planned_asks(count, reader))
}

#[component]
fn ShowPlannedAsks() -> Element {
    let asked = use_api(load_asked);
    let (line, can_read) = match &*asked.read() {
        Some(Ok(found)) => (format_asks(found), found.rule != YesRule::Guest),
        _ => (None, false),
    };
    rsx! {
        if let Some(line) = line {
            div { role: "status", class: "flex flex-wrap items-center justify-between gap-x-4",
                p { class: "min-w-0 text-base leading-6 text-foreground [overflow-wrap:anywhere]", "{line}" }
                if can_read {
                    Link { to: Route::AskedPosts {}, class: LINK, "Read them" }
                } else {
                    Link { to: Route::Publish {}, class: LINK, "See my week" }
                }
            }
        }
    }
}
