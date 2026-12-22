use dioxus::prelude::*;

use crate::sample::list_carriers;
use crate::sample::CarrierSample;
use crate::ui::card::Card;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::switch::Switch;
use crate::ui::toast::use_toasts;

const GOOD_SUCCESS_PERCENT: u32 = 90;

#[component]
pub fn Carriers() -> Element {
    rsx! {
        PageHeader { title: "Carriers", description: "The proxy routes that the scraper uses, with their health." }
        div { class: "grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
            for carrier in list_carriers() {
                CarrierCard { key: "{carrier.name}", carrier }
            }
        }
    }
}

#[component]
fn CarrierCard(carrier: CarrierSample) -> Element {
    let toasts = use_toasts();
    let mut is_active = use_signal(|| carrier.is_active);
    let name = carrier.name;
    let bar = if carrier.success_percent >= GOOD_SUCCESS_PERCENT {
        "bg-foreground/70"
    } else {
        "bg-warning"
    };
    let dimmed = if is_active() { "" } else { "opacity-60" };
    rsx! {
        Card { class: "p-5 {dimmed}",
            div { class: "flex items-start justify-between",
                div { class: "flex items-center gap-3",
                    div { class: "grid size-9 place-items-center rounded-md border border-border bg-muted text-muted-foreground", Icon { name: IconName::Server } }
                    div {
                        p { class: "font-semibold text-foreground", "{name}" }
                        p { class: "font-mono text-[11px] text-muted-foreground", "{carrier.proxy_url}" }
                    }
                }
                Switch {
                    is_on: is_active(),
                    on_toggle: move |is_on: bool| {
                        is_active.set(is_on);
                        let state = if is_on { "on" } else { "off" };
                        toasts.show(IconName::Server, format!("{name} is {state}."));
                    },
                }
            }
            div { class: "mt-5 space-y-2",
                div { class: "flex justify-between text-xs",
                    span { class: "text-muted-foreground", "Success rate" }
                    span { class: "font-medium text-foreground", "{carrier.success_percent}%" }
                }
                div { class: "h-2 overflow-hidden rounded-full bg-muted",
                    div { class: "h-full rounded-full {bar} transition-all duration-500", style: "width: {carrier.success_percent}%" }
                }
            }
            div { class: "mt-4 grid grid-cols-2 gap-2 text-xs",
                CarrierFact { icon: IconName::Globe, label: "Region", value: carrier.region.to_string() }
                CarrierFact { icon: IconName::Activity, label: "Latency", value: format!("{} ms", carrier.latency_millis) }
            }
        }
    }
}

#[component]
fn CarrierFact(icon: IconName, label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 rounded-md bg-muted/50 p-2.5",
            Icon { name: icon, class: "text-muted-foreground" }
            span { class: "text-muted-foreground", "{label}" }
            span { class: "ml-auto font-medium text-foreground", "{value}" }
        }
    }
}
