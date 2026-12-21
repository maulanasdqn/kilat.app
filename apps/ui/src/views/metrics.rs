use dioxus::prelude::*;

use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::stat_card::StatCard;

#[component]
pub fn Metrics() -> Element {
    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Metrics" }

            div { class: "grid grid-cols-1 md:grid-cols-3 gap-4",
                StatCard {
                    label: "Total Jobs",
                    value: "1,247",
                    description: "All time",
                }
                StatCard {
                    label: "Success Rate",
                    value: "96.8%",
                    description: "Last 24 hours",
                }
                StatCard {
                    label: "Avg Duration",
                    value: "2.3s",
                    description: "Last 24 hours",
                }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
                Card {
                    CardHeader {
                        h3 { class: "text-lg font-semibold", "Jobs Over Time" }
                    }
                    CardContent {
                        div { class: "h-64 flex items-center justify-center text-muted-foreground text-sm",
                            "Chart placeholder"
                        }
                    }
                }
                Card {
                    CardHeader {
                        h3 { class: "text-lg font-semibold", "Error Distribution" }
                    }
                    CardContent {
                        div { class: "h-64 flex items-center justify-center text-muted-foreground text-sm",
                            "Chart placeholder"
                        }
                    }
                }
            }
        }
    }
}
