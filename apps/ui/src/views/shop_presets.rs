use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::views::paged_list::ListControls;
use crate::views::table_parts::ShowPresetChip;
use crate::views::table_parts::CHIP_ROW;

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
        nav { class: CHIP_ROW, aria_label: "Sort the shops",
            for (value, label, icon) in SHOP_CHIPS {
                ShowPresetChip { key: "{value}", label, icon, is_active: selected == value,
                    on_pick: move |()| controls.set_view(value.to_string()),
                }
            }
        }
    }
}
