use dioxus::prelude::*;

use crate::api::post_types::PostProduct;
use crate::api::product_calls::save_product_link;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;

const LINK_FIELD: &str = "product-link";
const DRAW_MILLIS: u32 = 80;
const HELP: &str = "kilat reads the name, the price and the picture";
const LINE: &str = "flex min-h-14 w-full shrink-0 cursor-pointer items-center gap-3 rounded-lg \
    border-t border-border text-left text-base font-semibold text-foreground outline-none \
    hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring";
const FIELD: &str = "h-14 w-full rounded-lg border border-foreground/40 bg-transparent px-4 \
    text-base text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary";

#[component]
pub fn ShowLinkLine(website: String, on_choice: EventHandler<PostProduct>) -> Element {
    let mut is_open = use_signal(|| false);
    let open_form = move |_| async move {
        is_open.set(true);
        wait_for_millis(DRAW_MILLIS).await;
        move_to_field(LINK_FIELD);
    };
    rsx! {
        if is_open() {
            ShowLinkForm { website, on_choice, help: HELP }
        } else {
            button { r#type: "button", class: LINE, onclick: open_form,
                ShowIcon { name: IconName::Plus, class: "size-5" }
                "Add a product with its link"
            }
        }
    }
}

#[component]
pub fn ShowMissingLink(website: String, on_choice: EventHandler<PostProduct>) -> Element {
    rsx! {
        div { role: "status", class: "flex flex-col gap-1",
            h3 { class: "text-xl font-bold leading-7 text-foreground", "kilat does not have this product yet" }
            p { class: "text-base leading-6 text-foreground/80", "Is it new in your shop? Paste its link, and {HELP}" }
        }
        ShowLinkForm { website, on_choice }
    }
}

#[component]
fn ShowLinkForm(
    website: String,
    on_choice: EventHandler<PostProduct>,
    #[props(default)] help: Option<&'static str>,
) -> Element {
    let attempt = use_attempt();
    let mut link = use_signal(String::new);
    let is_running = attempt.is_running();
    let read = move || {
        if attempt.is_running() {
            return;
        }
        attempt.start(async move {
            if link.peek().trim().is_empty() {
                return Err(Problem::build("Paste the link of the product first", ""));
            }
            let product = save_product_link(&link.peek().clone()).await?;
            on_choice.call(product);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: LINK_FIELD, class: "text-base font-semibold leading-6 text-foreground", "Link of the product" }
            if let Some(help) = help {
                p { id: "link-help", class: "text-[0.9375rem] leading-6 text-muted-foreground", "{help}" }
            }
            input { id: LINK_FIELD, aria_describedby: help.map(|_| "link-help"), class: FIELD, r#type: "url", inputmode: "url", autocapitalize: "none", maxlength: 500, placeholder: "{website}/products/…", value: "{link}",
                onkeydown: move |event| if event.key() == Key::Enter { event.prevent_default(); read(); },
                oninput: move |event| link.set(event.value())
            }
        }
        ShowProblemBox { attempt }
        button { r#type: "button", class: "{MAIN} shrink-0", disabled: is_running, onclick: move |_| read(),
            if is_running { "kilat reads the product…" } else { "Read this product" }
        }
    }
}
