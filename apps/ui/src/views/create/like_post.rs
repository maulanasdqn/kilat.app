use dioxus::prelude::*;

use crate::api::carousel_types::Card;
use crate::api::client::fetch_json;
use crate::api::post_types::Post;
use crate::api::post_types::PostRequest;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::views::create::like_carousel::ShowCarouselButtons;
use crate::views::create::like_carousel::ShowLikedCarousel;
use crate::views::create::post_words::format_post_title;
use crate::views::create::product::use_own_products;
use crate::views::create::product::ShowPostPicture;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::start::use_allowance;
use crate::views::create::start::use_idea_reader;
use crate::views::create::start::use_post_start;
use crate::views::create::start::ShowIdeaField;
use crate::views::create::start::ShowWriteButton;
use crate::views::create::write_stop::has_stop;
use crate::views::create::write_stop::ShowWriteStop;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::find_owner_stop;
use crate::views::results::MORE_CAROUSELS;

const LINE: &str = "kilat starts it in the same way, and writes new words";
const CAROUSEL_LINE: &str = "It starts in the same way and has new words";
const TITLE: &str = "text-2xl font-bold leading-8 tracking-tight text-foreground";

#[component]
pub fn ShowLikePost(id: ReadSignal<String>) -> Element {
    let answer = use_api(move || {
        let path = format!("/posts/{id}");
        async move { fetch_json::<Post>(&path).await }
    });
    let list = ListQuery::default();
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Results { list }, label: "Results" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: TITLE, "kilat does not have this post" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(post)) => rsx! { ShowLikeForm { key: "{post.id}", post } },
            }
        }
    }
}

#[component]
fn ShowLikeForm(post: Post) -> Element {
    let like_id = post.id.clone();
    let card = post.find_first_card();
    let has_cards = card.is_some();
    let draft = use_signal(|| PostRequest {
        like_id: Some(like_id),
        has_cards,
        ..PostRequest::default()
    });
    let own = use_own_products(None, draft);
    let (attempt, start) = use_post_start(draft, own);
    let on_read = use_idea_reader(draft, own);
    let allowance = use_allowance();
    let is_owner = use_session().can_choose_plan();
    let has_bar = find_owner_stop(allowance.as_ref(), is_owner).is_none();
    let has_choice = has_cards && has_bar && !has_stop(allowance.as_ref());
    rsx! {
        ShowLikeHead { post, card }
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: start,
            ShowWriteStop { allowance: allowance.clone() }
            match own() {
                None => rsx! { ShowLoadingRows {} },
                Some(own) => rsx! { ShowProductChoice { own, draft } },
            }
            ShowIdeaField { draft, own, help: "You can leave it empty" }
            if has_choice {
                ShowActionBar {
                    ShowCarouselButtons { attempt, allowance, draft, main_class: MAIN_PART }
                }
            } else if has_bar {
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
fn ShowLikeHead(post: Post, card: Option<Card>) -> Element {
    let has_cards = card.is_some();
    let (title, line) = if has_cards {
        (MORE_CAROUSELS, CAROUSEL_LINE)
    } else {
        ("Make another one like this", LINE)
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "{line}" }
        }
        if has_cards {
            ShowLikedCarousel { post, card }
        } else {
            div { class: "flex items-center gap-4",
                ShowPostPicture { image: post.product.image_source(), class: "size-20" }
                p { class: "line-clamp-3 min-w-0 flex-1 break-words text-base font-semibold leading-6 text-foreground", "{format_post_title(&post)}" }
            }
        }
    }
}
