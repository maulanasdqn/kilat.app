use dioxus::prelude::*;

use crate::api::own_brand_types::BrandOffer;
use crate::route::Route;
use crate::views::own_brands::brand_words::format_offer_price;
use crate::views::own_brands::brand_words::format_offer_title;
use crate::views::plan::BUTTON;

#[component]
pub fn ShowBrandOffer(offer: BrandOffer, wanted: String) -> Element {
    rsx! {
        div { role: "status", class: "flex flex-col gap-4 rounded-lg bg-muted p-5",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-bold leading-7 text-foreground", "{format_offer_title(&offer)}" }
                p { class: "text-base leading-6 text-foreground/80", "{format_offer_price(&offer)}" }
                p { class: "break-words text-base leading-6 text-foreground/80", "Your plan has no more brands. We keep {wanted} for you" }
            }
            Link { to: Route::BrandPlans {}, class: BUTTON, "See the plans" }
        }
    }
}
