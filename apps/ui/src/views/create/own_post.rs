use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::idea_types::ProductAngle;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::types::Product;
use crate::api::types::ProductDetail;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::views::create::product::use_fit_products;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::start::use_allowance;
use crate::views::create::start::use_idea_reader;
use crate::views::create::start::use_post_start;
use crate::views::create::start::ShowIdeaField;
use crate::views::create::start::ShowWriteButton;
use crate::views::create::write_stop::ShowWriteStop;
use crate::views::format::format_price;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::find_owner_stop;
use crate::views::product_grid::ShowProductImage;
use crate::views::questions::places::TITLE;

const HELP: &str = "You can leave it empty. Then kilat says why people buy your product";

#[component]
pub fn ShowOwnPost(id: ReadSignal<String>) -> Element {
    let detail = use_api(move || {
        let path = format!("/products/{id}");
        async move { fetch_json::<ProductDetail>(&path).await }
    });
    let found = detail.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::ProductPage { id: id() }, label: "Back" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: TITLE, "kilat does not have this product" }
                    Link { to: Route::Products { list: ListQuery::default() }, class: "text-base font-semibold text-foreground hover:underline", "See all products" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(found)) => rsx! { ShowOwnForm { key: "{found.product.id}", product: found.product } },
            }
        }
    }
}

#[component]
fn ShowOwnForm(product: Product) -> Element {
    let draft = use_signal(|| PostRequest {
        angle: Some(ProductAngle::Reason),
        ..PostRequest::default()
    });
    let own = use_fit_products((None, product.title.clone()), draft);
    let (attempt, start) = use_post_start(draft, own);
    let on_read = use_idea_reader(draft, own);
    let allowance = use_allowance();
    let is_owner = use_session().can_choose_plan();
    let has_bar = find_owner_stop(allowance.as_ref(), is_owner).is_none();
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "Make a post for my own" }
            p { class: "text-base leading-6 text-muted-foreground", "kilat writes about your product, not about this one" }
        }
        ShowSeenProduct { product }
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: start,
            ShowWriteStop { allowance: allowance.clone() }
            match own() {
                None => rsx! { ShowLoadingRows {} },
                Some(own) => rsx! { ShowProductChoice { own, draft } },
            }
            ShowIdeaField { draft, own, help: HELP }
            if has_bar {
                ShowActionBar {
                    ShowWriteButton { attempt, allowance, on_read, main_class: MAIN_PART }
                }
            } else {
                ShowWriteButton { attempt, allowance, on_read }
            }
        }
    }
}

#[component]
fn ShowSeenProduct(product: Product) -> Element {
    rsx! {
        div { class: "flex items-center gap-4",
            div { class: "size-16 shrink-0 overflow-hidden rounded-lg bg-muted", ShowProductImage { product: product.clone() } }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{product.title}" }
                if product.price.is_some() {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_price(product.price, &product.currency)}" }
                }
            }
        }
    }
}
