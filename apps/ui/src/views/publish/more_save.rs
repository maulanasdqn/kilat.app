use dioxus::prelude::*;

use crate::api::carousel_calls::create_carousel_copy;
use crate::api::client::ApiError;
use crate::api::plan_calls::save_places;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::Attempt;
use crate::views::publish::more_words::CarouselRow;
use crate::views::publish::more_words::MoreChoice;
use crate::views::publish::plan_words::join_places;

async fn save_choice(post: &Post, choice: &MoreChoice) -> Result<Option<Post>, ApiError> {
    let copy = if choice.has_carousel {
        Some(create_carousel_copy(&post.id).await?)
    } else {
        None
    };
    if !choice.places.is_empty() {
        let planned = post.plan.iter().flat_map(|plan| plan.places.clone());
        let places: Vec<PostPlace> = planned.chain(choice.places.clone()).collect();
        save_places(&post.id, &places).await?;
    }
    Ok(copy)
}

pub fn use_choice_tap(attempt: Attempt, post: Post, row: CarouselRow) -> Callback<MoreChoice> {
    let pages = navigator();
    let toasts = use_toasts();
    use_callback(move |choice: MoreChoice| {
        let post = post.clone();
        let has_stop = choice.has_stop(row);
        let wanted = MoreChoice {
            has_carousel: choice.has_carousel && !has_stop,
            places: choice.places,
        };
        attempt.start(async move {
            let copy = save_choice(&post, &wanted).await?;
            if !wanted.places.is_empty() {
                let text = format!("{} added to your plan", join_places(&wanted.places));
                toasts.show(IconName::CircleCheck, text);
            }
            let id = post.id;
            match copy {
                Some(copy) => pages.push(Route::PostPage { id: copy.id }),
                None if has_stop => pages.push(Route::EmptyCredits { posts: 0, post: id }),
                None => pages.replace(Route::Planned { id }),
            };
            Ok(())
        });
    })
}
