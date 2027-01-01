use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const LOOK: &str =
    "flex min-h-11 w-fit items-center gap-1 rounded-md text-[0.9375rem] font-semibold \
    text-foreground outline-none hover:underline focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowSourceAd(ad_id: Option<String>) -> Element {
    let Some(id) = ad_id else {
        return rsx! {};
    };
    rsx! {
        Link { to: Route::AdPage { id }, class: LOOK,
            "See the ad behind this post"
            ShowIcon { name: IconName::ChevronRight, class: "size-4 shrink-0" }
        }
    }
}
