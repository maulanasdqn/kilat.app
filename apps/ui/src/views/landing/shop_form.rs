use dioxus::prelude::*;

use crate::route::Route;

const FIELD: &str = "h-14 w-full rounded-lg border border-muted-foreground/60 bg-card px-4 text-[1.0625rem] text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const BUTTON: &str = "motion-press flex h-14 w-full shrink-0 cursor-pointer items-center justify-center rounded-lg bg-brand px-6 text-[1.0625rem] font-bold text-neutral-900 hover:bg-brand/85 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring sm:w-auto";

#[component]
pub fn ShowShopForm() -> Element {
    let navigator = use_navigator();
    let mut shop = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        navigator.push(Route::SignUp { shop: shop() });
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            form { action: "/sign-up", method: "get", class: "flex flex-col gap-3 sm:flex-row", onsubmit: start,
                input {
                    id: "shop",
                    name: "shop",
                    r#type: "text",
                    inputmode: "url",
                    autocapitalize: "none",
                    autocomplete: "url",
                    aria_label: "Website or shop address",
                    placeholder: "yourshop.com",
                    class: FIELD,
                    value: "{shop}",
                    oninput: move |event| shop.set(event.value()),
                }
                button { r#type: "submit", class: BUTTON, "Show me ads in my market" }
            }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "You need no card" }
        }
    }
}
