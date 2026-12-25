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
use crate::views::create::own_picture::ShowOwnPicture;
use crate::views::create::post_words::format_no_cost;
use crate::views::create::post_words::format_priced_label;
use crate::views::create::start::has_own_product;
use crate::views::create::start::use_allowance;

const PRODUCT_TITLE: &str = "Add a picture and one sentence about your product";

#[component]
pub fn ShowMissingProduct(post: Post, on_change: EventHandler<Post>) -> Element {
    let draft = use_signal(PostRequest::default);
    let attempt = use_attempt();
    let allowance = use_allowance();
    let label = format_priced_label("Write my post", allowance.as_ref());
    let cost = format_no_cost(allowance.as_ref());
    let id = post.id.clone();
    let start = move |event: FormEvent| {
        event.prevent_default();
        let (id, request) = (id.clone(), draft());
        attempt.start(async move {
            if !has_own_product(&request) {
                return Err(Problem::build("Add the picture and the sentence first", ""));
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
            ShowOwnPicture { draft }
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
