use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::post_calls::save_used;
use crate::api::post_types::Post;
use crate::browser::copy_to_clipboard;
use crate::browser_media::save_image_file;
use crate::browser_media::send_shared_post;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::Attempt;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::post_ready::MAIN;
use crate::views::create::price_read::find_late_price;

const CLOSED_SHEET: &str = "closed";

async fn send_post_out(post: Post) -> Result<(Post, &'static str), ApiError> {
    let key = post.product.image_key.as_deref();
    let answer = send_shared_post(&post.words.build_text(), key).await;
    let text = match (answer.as_str(), key) {
        ("", Some(key)) => {
            save_image_file(key);
            "The words are copied. The picture is in your downloads"
        }
        _ => "The words are copied",
    };
    if answer == CLOSED_SHEET {
        return Ok((post, text));
    }
    Ok((save_used(&post.id).await?, text))
}

pub fn find_next_page(post: &Post) -> (Route, &'static str) {
    let id = post.id.clone();
    match (&post.plan, post.is_due) {
        (None, _) => (Route::Places { id }, "Plan this post"),
        (Some(_), true) => (Route::PhonePost { id }, "Post it from this phone"),
        (Some(_), false) => (Route::Planned { id }, "See the plan"),
    }
}

#[component]
pub fn ShowNextStep(
    post: Post,
    attempt: Attempt,
    is_busy: bool,
    on_change: EventHandler<Post>,
) -> Element {
    let toasts = use_toasts();
    let pages = use_navigator();
    let (to, label) = find_next_page(&post);
    let is_planned = post.plan.is_some();
    let used = post.clone();
    let use_words = move |_| {
        if let Some(late) = find_late_price(&used) {
            return on_change.call(late);
        }
        let used = used.clone();
        copy_to_clipboard(&used.words.build_text());
        attempt.start(async move {
            let (changed, text) = send_post_out(used).await?;
            on_change.call(changed);
            toasts.show(IconName::CircleCheck, text);
            Ok(())
        });
    };
    let phone = Route::PhonePost {
        id: post.id.clone(),
    };
    rsx! {
        button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| { pages.push(to.clone()); }, "{label}" }
        if !is_planned {
            button { r#type: "button", class: TEXT_LINK, disabled: is_busy, onclick: use_words, "Post it now" }
        } else if !post.is_due {
            Link { to: phone, class: TEXT_LINK, "Post it now" }
        }
    }
}
