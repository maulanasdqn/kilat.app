use dioxus::prelude::*;

use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;

#[component]
pub fn JobDetail(id: String) -> Element {
    rsx! {
        div { class: "space-y-6",
            div { class: "flex items-center gap-3",
                h2 { class: "text-2xl font-bold text-foreground",
                    "Job {id}"
                }
                Badge { variant: BadgeVariant::Success, "completed" }
            }

            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
                Card {
                    CardHeader {
                        h3 { class: "text-lg font-semibold", "Details" }
                    }
                    CardContent {
                        dl { class: "space-y-3 text-sm",
                            DetailRow { label: "URL", value: "https://example.com" }
                            DetailRow { label: "Tenant", value: "default" }
                            DetailRow { label: "Created", value: "2024-01-15 10:30" }
                            DetailRow { label: "Duration", value: "1.2s" }
                        }
                    }
                }

                Card {
                    CardHeader {
                        h3 { class: "text-lg font-semibold", "Logs" }
                    }
                    CardContent {
                        div { class: "bg-background rounded-md p-4 font-mono text-xs space-y-1",
                            p { class: "text-muted-foreground",
                                "[10:30:01] Started scrape"
                            }
                            p { class: "text-muted-foreground",
                                "[10:30:02] Fetched page content"
                            }
                            p { class: "text-success",
                                "[10:30:03] Completed"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DetailRow(label: &'static str, value: &'static str) -> Element {
    rsx! {
        div { class: "flex justify-between",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "text-foreground font-medium", "{value}" }
        }
    }
}
