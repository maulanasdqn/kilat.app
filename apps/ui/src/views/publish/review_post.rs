use dioxus::prelude::*;
use dioxus::router::Navigator;

use crate::api::plan_types::PostReview;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::route::Route;
use crate::views::carousel::ShowCardRow;
use crate::views::create::format_post_title;
use crate::views::create::use_post;
use crate::views::create::use_wish_end;
use crate::views::create::LoadedPost;
use crate::views::create::ShowClaimStep;
use crate::views::create::ShowDeletePost;
use crate::views::create::ShowOpenClaim;
use crate::views::create::ShowPostPicture;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::plan_words::find_problem_page;
use crate::views::publish::review_actions::ShowReviewActions;
use crate::views::publish::review_turn::ReviewStep;
use crate::views::publish::review_words::format_check_line;
use crate::views::publish::review_words::PlanChoice;

const LATER: &str = "-mr-3 min-h-11 shrink-0 cursor-pointer px-3 text-base font-semibold \
    text-foreground hover:underline";

fn use_post_change(
    (mut loaded, mut version): (LoadedPost, Signal<i32>),
    mut is_checking: Signal<bool>,
    send_step: Callback<ReviewStep>,
) -> Callback<Post> {
    use_callback(move |changed: Post| {
        let is_writing = changed.state == PostState::Writing;
        if changed.claims.is_empty() {
            is_checking.set(false);
        }
        loaded.set(Some(Ok(changed)));
        if is_writing {
            version += 1;
            send_step.call(ReviewStep::Changed);
        }
    })
}

fn show_post_page(pages: Navigator, id: &str) {
    pages.push(Route::PostPage { id: id.to_string() });
}

fn show_check(checked: &Post, pages: Navigator, mut is_checking: Signal<bool>) {
    if checked.has_video_claim() {
        pages.push(find_problem_page(checked));
    }
    is_checking.set(true);
}

#[component]
pub fn ShowReviewPost(
    first: Post,
    review: PostReview,
    place: String,
    on_step: EventHandler<(String, ReviewStep)>,
    children: Element,
) -> Element {
    let id = first.id.clone();
    let mut version = use_signal(|| 0);
    let loaded = use_post(ReadSignal::from(use_signal(|| id)), version);
    let mut is_checking = use_signal(|| false);
    let choice = use_signal(|| PlanChoice::build(&first, &review));
    let pages = use_navigator();
    let step_id = first.id.clone();
    let send_step = use_callback(move |step| on_step.call((step_id.clone(), step)));
    let on_change = use_post_change((loaded, version), is_checking, send_step);
    let post = loaded().and_then(Result::ok).unwrap_or(first);
    let page_id = post.id.clone();
    let on_edit = move |()| show_post_page(pages, &page_id);
    let checked = post.clone();
    let on_check = move |()| show_check(&checked, pages, is_checking);
    if is_checking() && !post.claims.is_empty() {
        return rsx! {
            for claim in post.claims.iter().take(1) {
                ShowClaimStep { key: "{claim.sentence}", post: post.clone(), on_change, on_edit: on_edit.clone(), on_close: move |()| is_checking.set(false) }
            }
        };
    }
    rsx! {
        div { class: "flex items-center justify-between gap-4",
            ShowReviewPlace { place }
            button { r#type: "button", class: LATER, onclick: move |_| send_step.call(ReviewStep::Later), "Later" }
        }
        {children}
        ShowReaderView { post: post.clone(), on_delete: move |()| send_step.call(ReviewStep::Deleted) }
        ShowReviewActions { post, choice, on_change, on_check, on_step: send_step, on_reload: move |()| version += 1 }
    }
}

#[component]
fn ShowReviewPlace(place: String) -> Element {
    rsx! {
        div { class: "flex min-w-0 flex-col gap-1",
            ShowBrandLine {}
            h1 { class: "text-base font-semibold leading-6 text-foreground", "{place}" }
        }
    }
}

#[component]
fn ShowReaderView(post: Post, on_delete: EventHandler<()>) -> Element {
    use_wish_end(&post);
    let is_writing = post.state == PostState::Writing;
    let (text, last_line) = (post.words.text.clone(), post.words.last_line.clone());
    rsx! {
        div { class: if is_writing { "flex flex-1 flex-col gap-4 opacity-60" } else { "flex flex-1 flex-col gap-4" }, aria_busy: is_writing,
            if !post.list_card_paths(None).is_empty() {
                ShowCardRow { post: post.clone() }
            } else if let Some(image) = post.product.image_source() {
                ShowPostPicture { image, class: "mx-auto aspect-[4/5] w-56" }
            }
            div { class: "flex flex-col gap-2",
                p { class: "break-words text-xl font-bold leading-7 text-foreground", "{format_post_title(&post)}" }
                p { class: "whitespace-pre-line break-words text-base leading-6 text-foreground", "{text}" }
                if !last_line.is_empty() {
                    p { class: "break-words text-base leading-6 text-foreground", "{last_line}" }
                }
            }
            if let Some(line) = format_check_line(&post).filter(|_| !is_writing) {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
            }
            if let Some(problem) = post.problem.clone() {
                p { role: "alert", class: "rounded-lg bg-muted p-4 text-base leading-6 text-foreground", "{problem}" }
            }
            ShowOpenClaim { post: post.clone() }
            if let Some(id) = post.ad_id.clone() {
                Link { to: Route::AdPage { id }, class: "inline-flex min-h-11 w-fit items-center text-base font-semibold text-foreground hover:underline", "See the ad it comes from" }
            }
            if !is_writing {
                ShowDeletePost { id: post.id.clone(), on_delete }
            }
        }
    }
}
