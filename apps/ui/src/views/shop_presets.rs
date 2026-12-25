use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::paged_list::ListControls;

const SHOP_CHIPS: [(&str, &str, IconName); 6] = [
    ("launches", "Most launches", IconName::Zap),
    ("growth", "Fastest growth", IconName::Activity),
    ("new", "New shops", IconName::Clock),
    ("ads", "Most ads", IconName::Megaphone),
    ("products", "Most products", IconName::ShoppingBag),
    ("recent", "Last read", IconName::Refresh),
];

#[component]
pub fn ShowShopPresets(controls: ListControls) -> Element {
    let selected = (controls.source)();
    rsx! {
        nav { class: "-mx-4 flex gap-1.5 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:flex-wrap sm:px-0", aria_label: "Sort the shops",
            for (value, label, icon) in SHOP_CHIPS {
                ShowPresetChip { key: "{value}", value, label, icon, is_active: selected == value, controls }
            }
        }
    }
}

#[component]
fn ShowPresetChip(
    value: &'static str,
    label: &'static str,
    icon: IconName,
    is_active: bool,
    controls: ListControls,
) -> Element {
    let look = if is_active {
        "border-foreground/30 bg-muted text-foreground"
    } else {
        "border-transparent text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    rsx! {
        button {
            r#type: "button",
            aria_pressed: is_active,
            class: "inline-flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-full border px-3 text-xs font-medium transition-colors {look}",
            onclick: move |_| controls.set_view(value.to_string()),
            ShowIcon { name: icon, class: "size-3.5 text-brand" }
            "{label}"
        }
    }
}
