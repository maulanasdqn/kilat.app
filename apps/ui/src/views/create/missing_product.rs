use dioxus::prelude::*;

use crate::api::post_calls::save_post_product;
use crate::api::post_types::Post;
use crate::api::post_types::PostRequest;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::create::delete::ShowDeletePost;
use crate::views::create::post_words::format_no_cost;
use crate::views::create::post_words::format_priced_label;
use crate::views::create::product::use_own_products;
use crate::views::create::request::build_shown_request;
use crate::views::create::request::has_own_product;
use crate::views::create::start::use_allowance;
use crate::views::create::subject::ShowBrandSubject;
use crate::views::load_state::ShowLoadingRows;

const PRODUCT_TITLE: &str = "Add a picture for your post";

#[component]
pub fn ShowMissingProduct(post: Post, on_change: EventHandler<Post>) -> Element {
    let draft = use_signal(PostRequest::default);
    let own = use_own_products(None, draft);
    let attempt = use_attempt();
    let allowance = use_allowance();
    let label = format_priced_label("Write my post", allowance.as_ref());
    let cost = format_no_cost(allowance.as_ref(), post.get_write_kind());
    let id = post.id.clone();
    let start = move |event: FormEvent| {
        event.prevent_default();
        let request = build_shown_request(&draft.peek(), own.peek().as_ref());
        let id = id.clone();
        attempt.start(async move {
            if !has_own_product(&request) {
                return Err(Problem::build("Add the picture first", ""));
            }
            on_change.call(save_post_product(&id, &request).await?);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: "text-2xl font-bold leading-8 tracking-tight text-foreground", "{PRODUCT_TITLE}" }
            p { role: "alert", class: "text-base leading-6 text-muted-foreground", "kilat found no product in your shop to use. {cost}" }
        }
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: start,
            match own() {
                None => rsx! { ShowLoadingRows {} },
                Some(own) => rsx! { ShowBrandSubject { subject: own.subject, draft } },
            }
            ShowActionBar {
                ShowMainPart {
                    ShowProblemBox { attempt }
                    ShowSubmitButton { label, is_running: attempt.is_running() }
                }
            }
        }
        ShowDeletePost { id: post.id.clone() }
    }
}
