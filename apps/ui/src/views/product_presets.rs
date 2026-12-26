use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::views::paged_list::ListControls;
use crate::views::product_choice::list_sorts;
use crate::views::product_choice::ProductChoice;
use crate::views::table_parts::ShowPresetChip;
use crate::views::table_parts::CHIP_ROW;

const SORT_ICONS: [(&str, &str, IconName); 4] = [
    ("sold", "Most sold", IconName::ShoppingBag),
    ("climbing", "Climbing this week", IconName::Activity),
    ("place", "Best sellers", IconName::BarChart),
    ("newest", "Newest", IconName::Clock),
];

#[component]
pub fn ShowProductPresets(controls: ListControls, choice: ProductChoice) -> Element {
    let sorts = list_sorts(&choice, &[]);
    let shown = SORT_ICONS
        .into_iter()
        .filter(|(value, _, _)| sorts.iter().any(|(sort, _)| sort == value));
    rsx! {
        nav { class: CHIP_ROW, aria_label: "Sort the products",
            for (value, label, icon) in shown {
                ShowPresetChip { key: "{value}", label, icon, is_active: choice.sort == value,
                    on_pick: {
                        let choice = choice.clone();
                        move |()| {
                            let mut next = choice.clone();
                            next.set_sort(value.to_string(), &[]);
                            controls.set_extra(next.build_extra());
                        }
                    },
                }
            }
        }
    }
}
