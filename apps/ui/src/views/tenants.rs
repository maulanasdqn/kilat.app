use dioxus::prelude::*;

use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;

struct TenantRow {
    name: &'static str,
    api_key: &'static str,
    is_active: bool,
}

fn build_sample_tenants() -> Vec<TenantRow> {
    vec![
        TenantRow {
            name: "Default Tenant",
            api_key: "sk-****-1234",
            is_active: true,
        },
        TenantRow {
            name: "Test Tenant",
            api_key: "sk-****-5678",
            is_active: false,
        },
    ]
}

#[component]
pub fn Tenants() -> Element {
    let tenants = build_sample_tenants();

    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Tenants" }

            Card {
                CardHeader {
                    h3 { class: "text-lg font-semibold", "All Tenants" }
                }
                CardContent {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-border",
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Name" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "API Key" }
                                th { class: "text-left p-3 text-muted-foreground font-medium", "Status" }
                            }
                        }
                        tbody {
                            for tenant in &tenants {
                                tr { class: "border-b border-border/50 hover:bg-muted/50",
                                    td { class: "p-3 text-foreground", "{tenant.name}" }
                                    td { class: "p-3 font-mono text-xs text-muted-foreground", "{tenant.api_key}" }
                                    td { class: "p-3",
                                        if tenant.is_active {
                                            Badge { variant: BadgeVariant::Success, "active" }
                                        } else {
                                            Badge { variant: BadgeVariant::Secondary, "inactive" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
