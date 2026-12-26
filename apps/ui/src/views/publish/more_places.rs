use dioxus::prelude::*;

use crate::api::article_types::find_article_copy;
use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::BlogSite;
use crate::api::carousel_calls::find_carousel_copy;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::plan_calls::load_plan_week;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Allowance;
use crate::api::post_types::Post;
use crate::api::public_settings::use_public_settings;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::publish::more_save::use_choice_tap;
use crate::views::publish::more_words::find_work_rows;
use crate::views::publish::more_words::format_left;
use crate::views::publish::more_words::format_new_yes;
use crate::views::publish::more_words::format_row;
use crate::views::publish::more_words::list_more_places;
use crate::views::publish::more_words::MoreChoice;
use crate::views::publish::more_words::WorkRows;
use crate::views::publish::more_words::SAME;
use crate::views::publish::new_work::ShowNewWork;
use crate::views::publish::places::set_place;
use crate::views::publish::places::ShowPlaceRow;
use crate::views::publish::plan_words::format_long_words;
use crate::views::publish::plan_words::format_plan_line;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::use_waiting_exit;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::posted::ShowPosted;

#[derive(Clone, PartialEq)]
struct MoreRoom {
    places: Vec<PostPlace>,
    last_places: Vec<PostPlace>,
    carousel: Option<Post>,
    article: Option<Post>,
    site: BlogSite,
    allowance: Option<Allowance>,
}

async fn load_room(post: &Post) -> Result<MoreRoom, ApiError> {
    let site = load_blog().await.unwrap_or_default();
    let week = load_plan_week(0).await?;
    Ok(MoreRoom {
        places: list_more_places(post, site.is_open && site.can_post()),
        last_places: week.last_places,
        carousel: find_carousel_copy(&post.id).await?,
        article: find_article_copy(&post.id).await?,
        site,
        allowance: fetch_json("/posts/allowance").await.ok(),
    })
}

#[component]
pub fn ShowMorePlaces(id: ReadSignal<String>) -> Element {
    use_waiting_exit(id);
    let mut post = use_one_post(id);
    let on_change = move |changed: Post| post.set(Some(Ok(changed)));
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match post() {
                Some(Ok(post)) if post.plan.is_none() => rsx! { ShowPosted { post, on_change } },
                Some(Ok(post)) => rsx! { ShowMoreRoom { post } },
                Some(Err(error)) => rsx! { ShowNoPost { error } },
                None => rsx! { ShowNoPost { error: None } },
            }
        }
    }
}

#[component]
fn ShowMoreRoom(post: Post) -> Element {
    let loaded = post.clone();
    let room = use_api(move || {
        let post = loaded.clone();
        async move { load_room(&post).await }
    });
    let answer = room.read().clone();
    match answer {
        Some(Ok(room)) => rsx! { ShowMoreForm { post, room } },
        Some(Err(error)) => rsx! { ShowNoPost { error } },
        None => rsx! { ShowNoPost { error: None } },
    }
}

#[component]
fn ShowMoreForm(post: Post, room: MoreRoom) -> Element {
    let session = use_session();
    let is_owner = session.can_choose_plan();
    let new_yes = format_new_yes(&post, (session.must_get_yes(), session.is_owner()));
    let is_writer_open = use_public_settings().is_writer_open;
    let mut rows = find_work_rows(&post, (room.allowance.as_ref(), is_owner));
    rows.carousel.is_open &= is_writer_open && room.carousel.is_none();
    rows.article.is_open &= is_writer_open && room.article.is_none();
    let copies: Vec<Post> = room.carousel.into_iter().chain(room.article).collect();
    let first = MoreChoice::build_first(&room.places, &room.last_places);
    let mut chosen = use_signal(|| first);
    let attempt = use_attempt();
    let on_save = use_choice_tap(attempt, post.clone(), rows);
    let has_rows = rows.has_open() || !room.places.is_empty();
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_save.call(chosen());
    };
    rsx! {
        ShowBackLink { to: Route::Planned { id: post.id.clone() }, label: "Your plan" }
        ShowMoreHead { post: post.clone(), has_rows }
        form { class: "flex flex-1 flex-col gap-3", onsubmit: save,
            for place in room.places.clone() {
                ShowPlaceRow { key: "{place.get_name()}", place, detail: format_row(SAME, rows.find_price(0)), problem: format_long_words(place, &post), is_chosen: chosen.read().places.contains(&place), on_choice: move |place| set_place(&mut chosen.write().places, place) }
            }
            ShowNewWork { copies, rows, site: room.site.clone(), chosen }
            if has_rows {
                ShowMoreEnd { attempt, choice: chosen(), rows, new_yes }
            }
        }
    }
}

#[component]
fn ShowMoreHead(post: Post, has_rows: bool) -> Element {
    let text = if has_rows {
        "Each place gets the same post at the same time"
    } else {
        "This post goes to each place now"
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            ShowPostTitle { title: "Post this idea in more places" }
            p { class: "text-base leading-6 text-muted-foreground", "{text}" }
        }
        div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-16" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 break-words text-base font-bold leading-6 text-foreground", "{format_post_title(&post)}" }
                if let Some(line) = format_plan_line(&post) {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
                }
            }
        }
    }
}

#[component]
fn ShowMoreEnd(
    attempt: Attempt,
    choice: MoreChoice,
    rows: WorkRows,
    new_yes: Option<String>,
) -> Element {
    let new_yes = new_yes.filter(|_| !choice.places.is_empty());
    let label = choice.format_label(rows);
    let sum = choice.format_sum(rows);
    let left = format_left(rows).filter(|_| choice.has_stop(rows));
    rsx! {
        ShowActionBar { class: "mt-3 gap-3",
            ShowMainPart {
                ShowProblemBox { attempt }
                if let Some(line) = new_yes {
                    p { role: "status", class: "break-words text-base leading-6 text-foreground", "{line}" }
                }
                p { role: "status", class: "text-base leading-6 text-foreground",
                    if let Some(sum) = sum { span { class: "font-semibold", "{sum}" } }
                    if let Some(left) = left { span { class: "text-muted-foreground", ". {left}" } }
                }
                button { r#type: "submit", class: MAIN, disabled: choice.is_empty() || attempt.is_running(), "{label}" }
            }
        }
    }
}
