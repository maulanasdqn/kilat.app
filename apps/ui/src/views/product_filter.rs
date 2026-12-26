use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::use_match_label;
use crate::views::filter_sheet::Choices;
use crate::views::filter_sheet::ShowChoiceRow;
use crate::views::filter_sheet::ShowFilterSheet;
use crate::views::filter_sheet::ShowSortList;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::market::Market;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::product_choice::list_sorts;
use crate::views::product_choice::ProductChoice;
use crate::views::product_choice::ANY;
use crate::views::product_start::add_brand_view;

const DAYS: [(&str, &str); 4] = [
    (ANY, "Any time"),
    ("7", "7 days"),
    ("30", "30 days"),
    ("90", "90 days"),
];
const SOURCES: [(&str, &str); 4] = [
    (ALL_SOURCES, "All"),
    ("tokopedia", "Tokopedia"),
    ("lazada", "Lazada"),
    ("shopify", "Shopify"),
];
fn build_currency_choices(codes: &[String]) -> Choices {
    let any = (ANY.to_string(), "All".to_string());
    let rest = codes.iter().map(|code| (code.clone(), code.clone()));
    std::iter::once(any).chain(rest).collect()
}

fn use_currency_codes(market: Market, source: Memo<String>) -> Vec<String> {
    let found = use_resource(move || {
        let view = market.find_view().unwrap_or_default();
        let path = format!("/products/currencies?{}", build_source_view(&source()));
        let path = add_view(&path, &view);
        async move { fetch_json::<Vec<String>>(&path).await }
    });
    let codes = found.read().clone();
    codes.and_then(Result::ok).unwrap_or_default()
}

#[component]
pub fn ShowProductFilterSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let market = use_market();
    let is_sold_shown = market.has_source("tokopedia");
    let start = ProductChoice::read(&(controls.source)(), &(controls.extra)(), is_sold_shown);
    let mut choice = use_signal(|| start);
    let path = use_memo(move || {
        let search = (controls.search)();
        let path = add_brand_view(&choice().build_count_path(&search), &search);
        add_view(&path, &market.find_view().unwrap_or_default())
    });
    let mut sources = build_choices(&SOURCES);
    sources.retain(|(value, _)| market.has_source(value));
    let label = use_match_label("product", path.into());
    let source = use_memo(move || choice().source);
    let codes = use_currency_codes(market, source);
    let known_codes = codes.clone();
    let save = move |()| {
        let picked = choice();
        controls.set_view(picked.source.clone());
        controls.set_extra(picked.build_extra());
        on_close.call(());
    };
    rsx! {
        ShowFilterSheet { title: "Filter the products", label, on_save: save, on_clear: move |()| choice.set(ProductChoice::read(ALL_SOURCES, "", is_sold_shown)), on_close,
            ShowChoiceRow { title: "Where it sells", options: sources, selected: choice().source, on_pick: move |source| choice.write().set_source(source) }
            ShowChoiceRow { title: "New in the shop for", options: build_choices(&DAYS), selected: choice().days, on_pick: move |days| choice.write().days = days }
            if codes.len() > 1 {
                ShowChoiceRow { title: "Currency", options: build_currency_choices(&codes), selected: choice().currency, on_pick: move |code| choice.write().set_currency(code),
                    if choice().currency == ANY { "Choose one currency to sort by price" }
                }
            }
            ShowSortList { options: list_sorts(&choice(), &codes), selected: choice().sort, on_pick: move |sort| choice.write().set_sort(sort, &known_codes) }
        }
    }
}
