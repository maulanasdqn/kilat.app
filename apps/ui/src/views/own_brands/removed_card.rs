use dioxus::prelude::*;

use crate::api::own_brand_calls::restore_own_brand;
use crate::api::own_brand_types::RemovedBrand;
use crate::browser::load_page_again;
use crate::route::Route;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::own_brands::brand_mark::ShowBrandMark;
use crate::views::own_brands::brand_words::format_brand_name;

const REMOVE_FIRST: &str = "Remove another brand first";
const LINK: &str = "inline-flex min-h-11 cursor-pointer items-center text-left text-base \
    font-semibold text-foreground hover:underline disabled:cursor-default disabled:opacity-60";

#[component]
pub fn ShowRemovedCard(brand: RemovedBrand, full: Option<String>, attempt: Attempt) -> Element {
    let name = format_brand_name(brand.name.as_deref()).to_string();
    let id = brand.id;
    let restore = move |_| {
        let (id, full) = (id.clone(), full.clone());
        attempt.start(async move {
            match restore_own_brand(&id).await {
                Ok(()) => load_page_again().await,
                Err(error) if error.is_quota() => match full {
                    Some(line) => return Err(Problem::build(&line, REMOVE_FIRST)),
                    None => {
                        navigator().push(Route::BrandPlans {});
                    }
                },
                Err(error) => return Err(error.into()),
            }
            Ok(())
        });
    };
    rsx! {
        div { class: "flex w-full items-center gap-4 rounded-lg border-2 border-muted p-4",
            ShowBrandMark { name: name.clone(), color: brand.color }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{name}" }
                span { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "Removed" }
                button { r#type: "button", class: LINK, aria_label: "Bring {name} back until {brand.last_day}", disabled: attempt.is_running(), onclick: restore,
                    "Bring it back until {brand.last_day}"
                }
            }
        }
    }
}
