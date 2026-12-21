use dioxus::prelude::*;

use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::stat_card::StatCard;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Dashboard" }

            div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4",
                StatCard { label: "Total Jobs", value: "0" }
                StatCard { label: "Active Tenants", value: "0" }
                StatCard { label: "Success Rate", value: "0%" }
                StatCard { label: "Avg Duration", value: "0ms" }
            }

            Card {
                CardHeader {
                    h3 { class: "text-lg font-semibold", "Recent Activity" }
                }
                CardContent {
                    p { class: "text-muted-foreground text-sm",
                        "No recent activity."
                    }
                }
            }
        }
    }
}
