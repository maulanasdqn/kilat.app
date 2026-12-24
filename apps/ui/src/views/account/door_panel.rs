use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::find_landing_words;
use crate::views::landing::ShowExamplePair;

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

#[component]
pub fn ShowDoorPanel() -> Element {
    let is_writer_open = use_public_settings().is_writer_open;
    let words = find_landing_words(is_writer_open);
    rsx! {
        aside { class: "relative hidden overflow-hidden border-l border-border bg-card lg:flex lg:flex-col lg:justify-center lg:px-14 xl:px-20",
            div { class: "pointer-events-none absolute -right-32 -top-48 size-[40rem] rounded-full bg-brand/10 blur-3xl" }
            div { class: "motion-page relative w-full max-w-xl",
                h2 { class: "mt-3 text-3xl font-bold tracking-tight text-foreground", "{words.title}" }
                div { class: "mt-8", ShowExamplePair { is_writer_open } }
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
