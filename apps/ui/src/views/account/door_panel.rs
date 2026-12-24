use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

struct DoorPoint {
    icon: IconName,
    title: &'static str,
    detail: &'static str,
}

const DOOR_POINTS: [DoorPoint; 4] = [
    DoorPoint {
        icon: IconName::Megaphone,
        title: "Ads that run now",
        detail: "Meta and Google ads in your market, checked each day.",
    },
    DoorPoint {
        icon: IconName::Store,
        title: "Shops to beat",
        detail: "Follow a shop and see its products and prices change.",
    },
    DoorPoint {
        icon: IconName::BarChart,
        title: "Best sellers that climb",
        detail: "Find the products that move up before the others see them.",
    },
    DoorPoint {
        icon: IconName::Bookmark,
        title: "Boards for ideas",
        detail: "Save the good ads on a board and share it with your team.",
    },
];

const BAR: &str = "rounded-full bg-muted-foreground/25";

#[component]
pub fn ShowDoorPanel() -> Element {
    rsx! {
        aside { class: "relative hidden overflow-hidden border-l border-border bg-card lg:flex lg:flex-col lg:justify-center lg:px-14 xl:px-20",
            div { class: "pointer-events-none absolute -right-32 -top-48 size-[40rem] rounded-full bg-brand/10 blur-3xl" }
            div { class: "motion-page relative w-full max-w-xl",
                p { class: "text-sm font-semibold text-brand", "Market research for sellers" }
                h2 { class: "mt-3 text-3xl font-bold tracking-tight text-foreground", "One place to watch your market" }
                ShowAdPreview {}
                ul { class: "mt-12 grid grid-cols-2 gap-x-8 gap-y-7",
                    for point in DOOR_POINTS.iter() {
                        ShowDoorPoint { icon: point.icon, title: point.title, detail: point.detail }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowDoorPoint(icon: IconName, title: &'static str, detail: &'static str) -> Element {
    rsx! {
        li { class: "flex gap-3.5",
            span { class: "flex size-9 shrink-0 items-center justify-center rounded-lg border border-border bg-background text-brand",
                ShowIcon { name: icon, class: "size-4" }
            }
            div {
                p { class: "text-sm font-semibold text-foreground", "{title}" }
                p { class: "mt-1 text-sm leading-relaxed text-muted-foreground", "{detail}" }
            }
        }
    }
}

#[component]
fn ShowAdPreview() -> Element {
    rsx! {
        div { aria_hidden: "true", class: "relative mt-10",
            div { class: "absolute inset-x-6 -bottom-3 h-full rounded-2xl border border-border bg-background/40" }
            div { class: "relative rounded-2xl border border-border bg-background p-5 shadow-2xl shadow-black/40",
                div { class: "flex items-center gap-3",
                    div { class: "size-10 rounded-full bg-muted" }
                    div { class: "space-y-2",
                        div { class: "h-2.5 w-32 {BAR}" }
                        div { class: "h-2 w-20 {BAR}" }
                    }
                    span { class: "ml-auto inline-flex items-center gap-1.5 rounded-full bg-brand/15 px-2.5 py-1 text-xs font-semibold text-brand",
                        span { class: "size-1.5 rounded-full bg-brand" }
                        "Running"
                    }
                }
                div { class: "mt-5 flex aspect-[16/8] items-center justify-center rounded-xl bg-gradient-to-br from-muted to-muted/30",
                    span { class: "flex size-12 items-center justify-center rounded-full bg-background/80 text-foreground",
                        ShowIcon { name: IconName::Play, class: "size-5 fill-current" }
                    }
                }
                div { class: "mt-5 space-y-2.5",
                    div { class: "h-2.5 w-full {BAR}" }
                    div { class: "h-2.5 w-4/5 {BAR}" }
                }
            }
        }
    }
}
