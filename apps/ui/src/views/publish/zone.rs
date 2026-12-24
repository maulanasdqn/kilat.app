use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::plan_calls::save_time_zone;
use crate::api::session::use_api;
use crate::browser_time::list_time_zones;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;

fn list_shown_zones(known: Option<Vec<String>>, current: &str) -> Vec<String> {
    let mut names = known.unwrap_or_default();
    if !current.is_empty() && !names.iter().any(|name| name == current) {
        names.insert(0, current.to_string());
    }
    names
}

#[component]
pub fn ShowZoneCard() -> Element {
    let mut week = use_api(|| load_plan_week(0));
    let zones = use_resource(list_time_zones);
    let attempt = use_attempt();
    let current = match &*week.read() {
        Some(Ok(week)) => week.time_zone.clone(),
        _ => String::new(),
    };
    let names = list_shown_zones(zones.read().clone(), &current);
    let save = move |event: FormEvent| {
        attempt.start(async move {
            save_time_zone(&event.value()).await?;
            week.restart();
            Ok(())
        });
    };
    rsx! {
        ShowCard {
            ShowCardHeader {
                div { class: "flex items-center gap-2",
                    div { class: "text-muted-foreground", ShowIcon { name: IconName::Clock } }
                    h3 { class: "font-semibold", "Time zone" }
                }
            }
            ShowCardContent { class: "space-y-4",
                label { class: "block space-y-2",
                    span { class: "block text-sm text-muted-foreground", "Your posts use this time. When you change it, each planned post stays at the same hour" }
                    select { class: FIELD, aria_label: "Time zone", disabled: attempt.is_running() || current.is_empty(), onchange: save,
                        for name in names {
                            option { key: "{name}", value: "{name}", selected: name == current, "{name.replace('_', \" \")}" }
                        }
                    }
                }
                ShowProblemBox { attempt }
            }
        }
    }
}
