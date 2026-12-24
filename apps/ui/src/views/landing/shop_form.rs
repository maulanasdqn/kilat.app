use dioxus::prelude::*;

use crate::route::Route;
use crate::views::landing::shop_address::read_shop_address;
use crate::views::landing::shop_address::ShopAddress;

static SHOP_TEXT: GlobalSignal<String> = Signal::global(String::new);

const FIELD: &str = "h-14 w-full rounded-lg border border-muted-foreground/60 bg-card px-4 text-[1.0625rem] text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const BUTTON: &str = "motion-press flex h-14 w-full shrink-0 cursor-pointer items-center justify-center rounded-lg bg-brand px-6 text-[1.0625rem] font-bold text-neutral-900 hover:bg-brand/85 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring sm:w-auto";

#[component]
pub fn ShowShopForm() -> Element {
    let navigator = use_navigator();
    let mut is_unknown = use_signal(|| false);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let shop = SHOP_TEXT.read().clone();
        is_unknown.set(read_shop_address(&shop) == ShopAddress::Unknown);
        if is_unknown() {
            return;
        }
        navigator.push(Route::SignUp { shop });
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
                    value: "{SHOP_TEXT}",
                    aria_invalid: is_unknown(),
                    aria_describedby: is_unknown().then_some("shop-problem"),
                    oninput: move |event| {
                        *SHOP_TEXT.write() = event.value();
                        is_unknown.set(false);
                    },
                }
                button { r#type: "submit", class: BUTTON, "Show me ads in my market" }
            }
            if is_unknown() {
                p { id: "shop-problem", role: "alert", class: "text-[0.9375rem] leading-6 text-destructive", "Write it like yourshop.com" }
            }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "You need no card" }
        }
    }
}
