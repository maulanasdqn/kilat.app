use dioxus::prelude::*;

use crate::api::article_types::create_article_copy;
use crate::api::carousel_calls::create_carousel_copy;
use crate::api::client::ApiError;
use crate::api::plan_calls::save_places;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::Attempt;
use crate::views::publish::more_words::MoreChoice;
use crate::views::publish::more_words::WorkRows;
use crate::views::publish::plan_words::join_places;

async fn save_choice(post: &Post, choice: &MoreChoice) -> Result<Vec<Post>, ApiError> {
    let mut copies = Vec::new();
    if choice.has_carousel {
        copies.push(create_carousel_copy(&post.id).await?);
    }
    if choice.has_article {
        copies.push(create_article_copy(&post.id).await?);
    }
    if !choice.places.is_empty() {
        let planned = post.plan.iter().flat_map(|plan| plan.places.clone());
        let places: Vec<PostPlace> = planned.chain(choice.places.clone()).collect();
        save_places(&post.id, &places).await?;
    }
    Ok(copies)
}

pub fn use_choice_tap(attempt: Attempt, post: Post, rows: WorkRows) -> Callback<MoreChoice> {
    let pages = navigator();
    let toasts = use_toasts();
    use_callback(move |choice: MoreChoice| {
        let post = post.clone();
        let has_stop = choice.has_stop(rows);
        let wanted = MoreChoice {
            has_carousel: choice.has_carousel && !has_stop,
            has_article: choice.has_article && !has_stop,
            places: choice.places,
        };
        attempt.start(async move {
            let copies = save_choice(&post, &wanted).await?;
            if !wanted.places.is_empty() {
                let text = format!("{} added to your plan", join_places(&wanted.places));
                toasts.show(IconName::CircleCheck, text);
            }
            let id = post.id;
            match copies.as_slice() {
                [copy] => pages.push(Route::PostPage {
                    id: copy.id.clone(),
                }),
                [] if has_stop => pages.push(Route::EmptyCredits { posts: 0, post: id }),
                [] => pages.replace(Route::Planned { id }),
                _ => pages.push(Route::Create {}),
            };
            Ok(())
        });
    })
}
