use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::post_types::PostProduct;
use crate::api::product_calls::load_choices;
use crate::api::product_calls::save_product_link;
use crate::api::product_calls::ProductChoices;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowCloseButton;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::product::ShowProductRow;
use crate::views::create::product_words::format_choice_count;
use crate::views::create::product_words::has_search;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::MAIN;

const TITLE: &str = "Your products";
const SEARCH: &str = "Search your products";
const TYPE_MILLIS: u32 = 300;
const MORE: &str = "min-h-14 w-full shrink-0 cursor-pointer text-base font-semibold \
    text-foreground hover:underline disabled:cursor-default";
const FIELD: &str = "h-14 w-full rounded-lg border border-foreground/40 bg-transparent px-4 \
    text-base text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary";

type FoundChoices = Option<Result<ProductChoices, ApiError>>;

#[derive(Clone, Copy, PartialEq)]
struct ChoiceList {
    search: Signal<String>,
    page: Signal<i64>,
    found: Signal<FoundChoices>,
    is_loading: Signal<bool>,
}

fn use_choice_list() -> ChoiceList {
    let (search, page) = (use_signal(String::new), use_signal(|| 1_i64));
    let (mut found, mut is_loading) = (use_signal(|| FoundChoices::None), use_signal(|| false));
    use_api(move || {
        let (text, page) = (search(), page());
        async move {
            is_loading.set(true);
            if page == 1 && found.peek().is_some() {
                wait_for_millis(TYPE_MILLIS).await;
            }
            let answer = load_choices(&text, page).await;
            let old = found.peek().clone().and_then(Result::ok);
            found.set(Some(match (answer, old) {
                (Ok(next), Some(old)) if page > 1 => Ok(old.join_page(next)),
                (answer, _) => answer,
            }));
            is_loading.set(false);
            Ok(())
        }
    });
    ChoiceList {
        search,
        page,
        found,
        is_loading,
    }
}

fn stop_enter(event: &KeyboardEvent) {
    if event.key() == Key::Enter {
        event.prevent_default();
    }
}

#[component]
pub fn ShowProductSheet(
    on_choice: EventHandler<PostProduct>,
    on_close: EventHandler<()>,
) -> Element {
    let list = use_choice_list();
    let found = (list.found)();
    let known = found.as_ref().and_then(|found| found.as_ref().ok());
    let is_searched = !list.search.read().is_empty();
    let can_search = is_searched || known.is_some_and(has_search);
    rsx! {
        ShowSheet { label: TITLE, place: SheetPlace::Page, on_close,
            div { class: "flex shrink-0 flex-col gap-4 px-5 pt-4",
                div { class: "flex items-center justify-between gap-3",
                    h2 { class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{TITLE}" }
                    ShowCloseButton { on_close }
                }
                if can_search {
                    ShowSearchField { list }
                }
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-5 pb-6 pt-4",
                match found {
                    None => rsx! { ShowLoadingRows {} },
                    Some(Err(error)) => rsx! { ShowErrorText { error } },
                    Some(Ok(choices)) => rsx! { ShowChoices { choices, list, on_choice } },
                }
            }
        }
    }
}

#[component]
fn ShowSearchField(list: ChoiceList) -> Element {
    let (mut search, mut page) = (list.search, list.page);
    let (icon, look) = if (list.is_loading)() {
        (IconName::Loader, "animate-spin text-muted-foreground")
    } else {
        (IconName::Search, "text-muted-foreground")
    };
    rsx! {
        label { class: "flex h-14 items-center gap-3 rounded-lg border border-foreground/40 bg-card px-4 focus-within:border-primary",
            ShowIcon { name: icon, class: look }
            input { class: "w-full min-w-0 bg-transparent text-base text-foreground outline-none placeholder:text-muted-foreground", r#type: "search", aria_label: SEARCH, placeholder: SEARCH, maxlength: 100, value: "{search}",
                onkeydown: move |event| stop_enter(&event),
                oninput: move |event| { search.set(event.value()); page.set(1); }
            }
        }
    }
}

#[component]
fn ShowChoices(
    choices: ProductChoices,
    list: ChoiceList,
    on_choice: EventHandler<PostProduct>,
) -> Element {
    if choices.products.is_empty() {
        return rsx! { ShowLinkForm { website: choices.website, on_choice } };
    }
    let line = format_choice_count(&choices, &list.search.read());
    let has_more = choices.has_more();
    rsx! {
        p { role: "status", class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
        ul { class: "flex flex-col divide-y divide-border",
            for product in choices.products {
                li { key: "{product.id:?}",
                    button { r#type: "button", class: "w-full cursor-pointer rounded-lg py-3 text-left outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring", onclick: move |_| on_choice.call(product.clone()), ShowProductRow { product: product.clone() } }
                }
            }
        }
        if has_more {
            ShowMoreButton { list }
        }
    }
}

#[component]
fn ShowMoreButton(list: ChoiceList) -> Element {
    let is_loading = (list.is_loading)();
    let mut page = list.page;
    let mut load_more = move || {
        if !is_loading {
            page += 1;
        }
    };
    rsx! {
        button { r#type: "button", class: MORE, disabled: is_loading, onclick: move |_| load_more(),
            onvisible: move |event| if event.is_intersecting().unwrap_or(false) { load_more() },
            if is_loading { "More products load…" } else { "Show more products" }
        }
    }
}

#[component]
fn ShowLinkForm(website: String, on_choice: EventHandler<PostProduct>) -> Element {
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
        div { role: "status", class: "flex flex-col gap-1",
            h3 { class: "text-xl font-bold leading-7 text-foreground", "kilat does not have this product yet" }
            p { class: "text-base leading-6 text-foreground/80", "Is it new in your shop? Paste its link, and kilat reads the name, the price and the picture" }
        }
        div { class: "flex flex-col gap-2",
            label { r#for: "product-link", class: "text-base font-semibold leading-6 text-foreground", "Link of the product" }
            input { id: "product-link", class: FIELD, r#type: "url", inputmode: "url", autocapitalize: "none", maxlength: 500, placeholder: "{website}/products/…", value: "{link}",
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
