use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_filter::AdChoice;
use crate::views::country_words::find_countries;
use crate::views::country_words::format_countries;
use crate::views::market::use_market;
use crate::views::paged_list::ListControls;

#[component]
pub fn ShowLimitChip(controls: ListControls) -> Element {
    let choice = AdChoice::read(&(controls.source)(), &(controls.extra)());
    let known = (use_market().known)();
    let codes = choice.country.iter().flat_map(|codes| codes.split(','));
    let codes: Vec<String> = codes.map(str::to_string).collect();
    let place = find_countries(&codes, &known);
    let title = match (&choice.brand, &choice.product) {
        (_, Some(_)) => "Ads that lead to one product".to_string(),
        (Some(brand), None) => format!("Ads from {brand}"),
        (None, None) => format!("Ads in {}", format_countries(&place)),
    };
    let all = AdChoice {
        brand: None,
        product: None,
        country: None,
        ..choice
    };
    rsx! {
        div { class: "flex items-center justify-between gap-3",
            h2 { class: "text-lg font-bold text-foreground", "{title}" }
            button { class: "inline-flex h-11 cursor-pointer items-center gap-1 text-[0.9375rem] font-semibold text-foreground hover:underline", onclick: move |_| controls.set_extra(all.build_extra()),
                "All ads"
                ShowIcon { name: IconName::X, class: "size-4" }
            }
        }
    }
}
