use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::post_types::PostProduct;
use crate::api::product_calls::load_choices;
use crate::api::product_calls::ProductChoices;
use crate::api::session::use_api;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowCloseButton;
use crate::ui::sheet::ShowSheet;
use crate::views::create::product::ShowProductRow;
use crate::views::create::product_link::ShowLinkLine;
use crate::views::create::product_link::ShowMissingLink;
use crate::views::create::product_words::format_choice_count;
use crate::views::create::product_words::has_search;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::has_mouse;

const TITLE: &str = "Your products";
const SEARCH: &str = "Search your products";
const SEARCH_FIELD: &str = "product-search";
const TYPE_MILLIS: u32 = 300;
const MORE: &str = "min-h-14 w-full shrink-0 cursor-pointer text-base font-semibold \
    text-foreground hover:underline disabled:cursor-default";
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
            div { class: "relative flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-5 pb-6 pt-4",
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
            input { id: SEARCH_FIELD, class: "w-full min-w-0 bg-transparent text-base text-foreground outline-none placeholder:text-muted-foreground", r#type: "search", aria_label: SEARCH, placeholder: SEARCH, maxlength: 100, value: "{search}",
                onmounted: move |_| async move { if has_mouse().await { move_to_field(SEARCH_FIELD); } },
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
        return rsx! { ShowMissingLink { website: choices.website, on_choice } };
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
        } else {
            ShowLinkLine { website: choices.website, on_choice }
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
        if is_loading {
            button { r#type: "button", class: MORE, disabled: true, "More products load…" }
        } else {
            button { r#type: "button", class: MORE, onclick: move |_| load_more(),
                onvisible: move |event| if event.is_intersecting().unwrap_or(false) { load_more() },
                "Show more products"
            }
        }
    }
}
