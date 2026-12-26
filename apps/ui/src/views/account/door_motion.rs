use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const LINE_PATH: &str = "M12 44 C 30 20, 40 92, 52 78 S 76 30, 86 40";

struct Tile {
    icon: IconName,
    label: &'static str,
    place: &'static str,
}

const TILES: [Tile; 3] = [
    Tile {
        icon: IconName::Megaphone,
        label: "Ad",
        place: "left-[8%] bottom-[12%]",
    },
    Tile {
        icon: IconName::Store,
        label: "Shop",
        place: "left-[44%] bottom-[4%]",
    },
    Tile {
        icon: IconName::BarChart,
        label: "Best seller",
        place: "left-[74%] bottom-[14%]",
    },
];

#[component]
pub fn ShowDoorBackdrop() -> Element {
    rsx! {
        div { class: "pointer-events-none absolute inset-0", aria_hidden: "true",
            div { class: "door-glow absolute -bottom-40 left-1/2 h-80 w-[120%] -translate-x-1/2 rounded-[100%] bg-brand/25 blur-3xl" }
            div { class: "absolute -bottom-[95%] left-1/2 aspect-square w-[150%] -translate-x-1/2 overflow-hidden rounded-full border-t border-brand/40 shadow-[0_-30px_90px_-30px] shadow-brand/50",
                div { class: "door-horizon absolute inset-0 text-muted-foreground/45" }
            }
            div { class: "absolute -right-40 -top-56 size-[36rem] rounded-full bg-brand/10 blur-3xl" }
            ShowTileLines {}
            for tile in TILES {
                ShowFloatTile { icon: tile.icon, label: tile.label, place: tile.place }
            }
        }
    }
}

#[component]
fn ShowTileLines() -> Element {
    rsx! {
        svg { class: "absolute inset-x-0 bottom-0 h-[22%] w-full text-brand/60", view_box: "0 0 100 100", preserve_aspect_ratio: "none", fill: "none",
            path { class: "door-line", d: LINE_PATH, stroke: "currentColor", stroke_width: "1.2", vector_effect: "non-scaling-stroke" }
        }
    }
}

#[component]
fn ShowFloatTile(icon: IconName, label: &'static str, place: &'static str) -> Element {
    rsx! {
        div { class: "door-float absolute {place}",
            div { class: "relative flex items-center gap-2 rounded-xl border border-border bg-background/80 p-2 pr-3 shadow-lg backdrop-blur-sm",
                span { class: "flex size-8 items-center justify-center rounded-lg bg-muted text-foreground",
                    ShowIcon { name: icon, class: "size-4" }
                }
                span { class: "text-xs font-medium text-muted-foreground", "{label}" }
                span { class: "absolute -right-1.5 -top-1.5 flex size-4 items-center justify-center rounded-full bg-brand text-black",
                    ShowIcon { name: IconName::Check, class: "size-2.5" }
                }
            }
        }
    }
}
