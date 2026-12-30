use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::plan_calls::load_review;
use crate::api::plan_types::PostReview;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::browser::move_to_title;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::review_end::ShowReviewEnd;
use crate::views::publish::review_last::ShowLastStep;
use crate::views::publish::review_post::ShowReviewPost;
use crate::views::publish::review_turn::ReviewStep;
use crate::views::publish::review_turn::ReviewTurn;

#[component]
pub fn ShowReview() -> Element {
    let answer = use_api(load_review);
    let mut review = use_signal(|| None::<Result<PostReview, ApiError>>);
    use_effect(move || review.set(answer.read().clone()));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-5",
            match review() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(found)) => rsx! {
                    ShowReviewTurn { review: found, on_review: move |next| review.set(Some(Ok(next))) }
                },
            }
        }
    }
}

#[component]
fn ShowReviewTurn(review: PostReview, on_review: EventHandler<PostReview>) -> Element {
    let mut turn = use_signal(ReviewTurn::default);
    let shown: Vec<Post> = turn.read().find_shown(&review.posts).into_iter().collect();
    let old = review.clone();
    let on_step = use_callback(move |(id, step): (String, ReviewStep)| {
        turn.write().add_step(id.clone(), &step);
        if let ReviewStep::Planned(next, _) = step {
            on_review.call(next);
        } else if step == ReviewStep::Deleted {
            let mut next = old.clone();
            next.posts.retain(|post| post.id != id);
            on_review.call(next);
        }
        move_to_title();
    });
    let on_undo = use_callback(move |next| {
        turn.write().delete_last();
        on_review.call(next);
        move_to_title();
    });
    let last = turn.read().find_last(shown.first());
    rsx! {
        if shown.is_empty() {
            ShowReviewEnd { planned: turn.read().planned, open: review.posts.len(),
                on_plan_later: move |()| turn.write().reset_later(),
                ShowLastStep { last: last.clone(), on_undo }
            }
        }
        for post in shown {
            ShowReviewPost { key: "{post.id}", place: turn.read().format_place(&review.posts), first: post, review: review.clone(), on_step,
                ShowLastStep { last: last.clone(), on_undo }
            }
        }
    }
}
