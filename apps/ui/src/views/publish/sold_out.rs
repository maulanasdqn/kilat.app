use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::stock_types::save_stock_choice;
use crate::api::stock_types::StockChoice;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::format_post_title;
use crate::views::create::format_priced_label;
use crate::views::create::open_product_list;
use crate::views::create::use_allowance;
use crate::views::create::ShowPostPicture;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::stock_words::format_back;
use crate::views::publish::stock_words::format_sold_out;
use crate::views::publish::stock_words::format_wait_help;
use crate::views::yes::format_place_time;

#[component]
pub fn ShowSoldOut(post: Post, on_change: EventHandler<Post>) -> Element {
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-2",
            ShowBrandLine {}
            h1 { class: "{TITLE} break-words", "{format_sold_out(&post)}" }
            p { class: "text-base leading-6 text-foreground/80", "We looked at your shop before the post went out. It is still here, and nobody saw it" }
        }
        ShowStockPost { post: post.clone(), line: format_place_time(&post) }
        div { class: "flex flex-col gap-1",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "You can wait" }
            p { class: "break-words text-base leading-6 text-foreground/80", "{format_wait_help(&post)}" }
        }
        ShowStockActions { id: post.id, on_change }
    }
}

#[component]
fn ShowStockPost(post: Post, line: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-20" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground", "{format_post_title(&post)}" }
                if !line.is_empty() {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
                }
            }
        }
    }
}

#[component]
fn ShowStockActions(id: String, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let allowance = use_allowance();
    let pages = navigator();
    let save = use_callback(move |choice: StockChoice| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(save_stock_choice(&id, choice).await?);
            Ok(())
        });
    });
    let other = format_priced_label("Write about another product", allowance.as_ref());
    let is_busy = attempt.is_running();
    rsx! {
        ShowActionBar {
            ShowMainPart {
                ShowProblemBox { attempt }
                button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| save.call(StockChoice::Wait), "Wait until it is back" }
            }
            button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| save.call(StockChoice::Anyway), "Post it anyway" }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| {
                open_product_list();
                pages.push(Route::Create {});
            }, "{other}" }
        }
    }
}

#[component]
pub fn ShowStockWait(post: Post) -> Element {
    let (title, help, label) = if post.is_stock_back() {
        let help = "People can buy it again. Choose a new time for your post".to_string();
        (format_back(&post), help, "Choose a new time")
    } else {
        let help = format_wait_help(&post);
        ("Your post waits".to_string(), help, "Choose a time now")
    };
    let look = if post.is_stock_back() { MAIN } else { SECOND };
    let id = post.id.clone();
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-2",
            h1 { class: "{TITLE} break-words", "{title}" }
            p { role: "status", class: "break-words text-base leading-6 text-foreground/80", "{help}" }
        }
        ShowStockPost { post, line: "" }
        div { class: "flex flex-col gap-3",
            Link { to: Route::Places { id }, class: look, "{label}" }
            Link { to: Route::Publish {}, class: TEXT_LINK, "See my week" }
        }
    }
}
