use dioxus::prelude::*;

use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;

struct CarrierRow {
    name: &'static str,
    proxy_url: &'static str,
    is_active: bool,
    success_rate: &'static str,
}

fn build_sample_carriers() -> Vec<CarrierRow> {
    vec![
        CarrierRow {
            name: "Primary Proxy",
            proxy_url: "socks5://proxy1.example.com:1080",
            is_active: true,
            success_rate: "98.5%",
        },
        CarrierRow {
            name: "Backup Proxy",
            proxy_url: "socks5://proxy2.example.com:1080",
            is_active: true,
            success_rate: "95.2%",
        },
    ]
}

#[component]
pub fn Carriers() -> Element {
    let carriers = build_sample_carriers();

    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Carriers" }

            Card {
                CardHeader {
                    h3 { class: "text-lg font-semibold", "Proxy Carriers" }
                }
                CardContent {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-border",
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Name" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Proxy URL" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Status" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Success Rate" }
                            }
                        }
                        tbody {
                            for carrier in &carriers {
                                tr { class: "border-b border-border/50 hover:bg-muted/50",
                                    td { class: "p-3 text-foreground", "{carrier.name}" }
                                    td { class: "p-3 font-mono text-xs text-muted-foreground",
                                        "{carrier.proxy_url}"
                                    }
                                    td { class: "p-3",
                                        if carrier.is_active {
                                            Badge { variant: BadgeVariant::Success, "active" }
                                        } else {
                                            Badge { variant: BadgeVariant::Secondary, "inactive" }
                                        }
                                    }
                                    td { class: "p-3 text-foreground", "{carrier.success_rate}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
