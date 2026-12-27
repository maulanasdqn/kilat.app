use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::own_brand_calls::remove_own_brand;
use crate::api::own_brand_types::OwnBrand;
use crate::browser::open_address;
use crate::layout::ShowBackLink;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::own_brands::brand_mark::ShowBrandMark;
use crate::views::own_brands::brand_words::format_brand_name;
use crate::views::own_brands::brand_words::format_lost_plans;
use crate::views::own_brands::brand_words::format_removed_name;
use crate::views::own_brands::OWN_BRANDS;
use crate::views::plan::BUTTON;
use crate::views::plan::OUTLINE;

const TEXT: &str = "text-base leading-6 text-muted-foreground";

#[component]
pub fn ShowRemoveBrand(brand: OwnBrand, last_day: String) -> Element {
    let attempt = use_attempt();
    let name = format_removed_name(brand.name.as_deref()).to_string();
    let id = brand.id;
    let remove = move |()| {
        let id = id.clone();
        attempt.start(async move {
            remove_own_brand(&id).await?;
            open_address("/settings/brands");
            Ok(())
        });
    };
    rsx! {
        ShowBackLink { to: OWN_BRANDS, label: "Your brands" }
        div { class: "flex flex-col gap-1",
            h1 { class: "break-words text-3xl font-bold tracking-tight text-foreground", "Remove {name}?" }
            p { class: TEXT, "You can bring it back until {last_day}" }
        }
        div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
            ShowBrandMark { name: format_brand_name(brand.name.as_deref()).to_string(), color: brand.color }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{format_brand_name(brand.name.as_deref())}" }
                if let Some(line) = format_lost_plans(brand.planned) {
                    span { class: "text-[0.9375rem] leading-[1.375rem] text-warning", "{line}" }
                }
            }
        }
        div { class: "flex flex-col gap-1",
            h2 { class: "text-lg font-bold leading-[1.5625rem] text-foreground", "You can add another brand" }
            p { class: TEXT, "Your credits, your plan and your other brands stay as they are" }
        }
        ShowActionBar {
            ShowMainPart {
                ShowProblemBox { attempt }
                Link { to: OWN_BRANDS, class: BUTTON, "Keep {name}" }
                ShowLongPress { label: "Remove {name}", class: "{OUTLINE} rounded-md px-3", disabled: attempt.is_running(), on_done: remove }
            }
        }
    }
}
