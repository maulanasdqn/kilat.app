use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::views::ad_filter::AdChoice;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::table_parts::ShowPresetChip;
use crate::views::table_parts::CHIP_ROW;

const ALL_MEDIA: &str = "all";
const SORT_CHIPS: [(&str, &str, IconName); 2] = [
    ("running", "Longest running", IconName::Activity),
    ("newest", "Newest", IconName::Clock),
];
const MEDIA_CHIPS: [(&str, &str, IconName); 2] = [
    ("video", "Video ads", IconName::Play),
    ("image", "Picture ads", IconName::Image),
];
const SOURCE_CHIPS: [(&str, &str, IconName); 2] = [
    ("meta_ads", "Meta", IconName::Megaphone),
    ("google_ads", "Google", IconName::Search),
];

fn build_toggle(selected: &str, value: &str, other: &str) -> String {
    let next = if selected == value { other } else { value };
    next.to_string()
}

#[component]
pub fn ShowAdPresets(controls: ListControls) -> Element {
    let source = (controls.source)();
    let choice = AdChoice::read(&source, &(controls.extra)());
    rsx! {
        nav { class: "{CHIP_ROW} max-sm:hidden", aria_label: "Sort and narrow the ads",
            ShowSortChips { controls, choice: choice.clone() }
            ShowMediaChips { controls, choice }
            for (value, label, icon) in SOURCE_CHIPS {
                ShowPresetChip { key: "{value}", label, icon, is_active: source == value,
                    on_pick: {
                        let next = build_toggle(&source, value, ALL_SOURCES);
                        move |()| controls.set_view(next.clone())
                    },
                }
            }
        }
    }
}

#[component]
fn ShowSortChips(controls: ListControls, choice: AdChoice) -> Element {
    rsx! {
        for (value, label, icon) in SORT_CHIPS {
            ShowPresetChip { key: "{value}", label, icon, is_active: choice.sort == value,
                on_pick: {
                    let next = AdChoice { sort: value.to_string(), ..choice.clone() };
                    move |()| controls.set_extra(next.build_extra())
                },
            }
        }
    }
}

#[component]
fn ShowMediaChips(controls: ListControls, choice: AdChoice) -> Element {
    rsx! {
        for (value, label, icon) in MEDIA_CHIPS {
            ShowPresetChip { key: "{value}", label, icon, is_active: choice.media == value,
                on_pick: {
                    let media = build_toggle(&choice.media, value, ALL_MEDIA);
                    let next = AdChoice { media, ..choice.clone() };
                    move |()| controls.set_extra(next.build_extra())
                },
            }
        }
    }
}
