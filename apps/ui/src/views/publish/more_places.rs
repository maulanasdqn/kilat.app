use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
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
use crate::views::publish::more_words::find_carousel_row;
use crate::views::publish::more_words::find_copy_label;
use crate::views::publish::more_words::format_left;
use crate::views::publish::more_words::format_new_yes;
use crate::views::publish::more_words::format_row;
use crate::views::publish::more_words::list_more_places;
use crate::views::publish::more_words::CarouselRow;
use crate::views::publish::more_words::MoreChoice;
use crate::views::publish::more_words::CARDS;
use crate::views::publish::more_words::NEW_TITLE;
use crate::views::publish::more_words::SAME;
use crate::views::publish::places::set_place;
use crate::views::publish::places::ShowChoiceRow;
use crate::views::publish::places::ShowPlaceRow;
use crate::views::publish::plan_words::format_long_words;
use crate::views::publish::plan_words::format_plan_line;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::use_waiting_exit;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::posted::ShowPosted;

#[derive(Clone, PartialEq)]
struct MoreRoom {
    places: Vec<PostPlace>,
    last_places: Vec<PostPlace>,
    copy: Option<Post>,
    allowance: Option<Allowance>,
}

async fn load_room(post: &Post) -> Result<MoreRoom, ApiError> {
    let site = load_blog().await.unwrap_or_default();
    let week = load_plan_week(0).await?;
    Ok(MoreRoom {
        places: list_more_places(post, site.is_open && site.can_post()),
        last_places: week.last_places,
        copy: find_carousel_copy(&post.id).await?,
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
    let row = find_carousel_row(&post, (room.allowance.as_ref(), is_owner));
    let row = CarouselRow {
        is_open: row.is_open && is_writer_open && room.copy.is_none(),
        ..row
    };
    let first = MoreChoice::build_first(&room.places, &room.last_places);
    let mut chosen = use_signal(|| first);
    let attempt = use_attempt();
    let on_save = use_choice_tap(attempt, post.clone(), row);
    let has_rows = row.is_open || !room.places.is_empty();
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_save.call(chosen());
    };
    rsx! {
        ShowBackLink { to: Route::Planned { id: post.id.clone() }, label: "Your plan" }
        ShowMoreHead { post: post.clone(), has_rows }
        form { class: "flex flex-1 flex-col gap-3", onsubmit: save,
            for place in room.places.clone() {
                ShowPlaceRow { key: "{place.get_name()}", place, detail: format_row(SAME, row.price.map(|_| 0)), problem: format_long_words(place, &post), is_chosen: chosen.read().places.contains(&place), on_choice: move |place| set_place(&mut chosen.write().places, place) }
            }
            ShowNewWork { copy: room.copy, row, chosen }
            if has_rows {
                ShowMoreEnd { attempt, choice: chosen(), row, new_yes }
            }
        }
    }
}

#[component]
fn ShowNewWork(copy: Option<Post>, row: CarouselRow, chosen: Signal<MoreChoice>) -> Element {
    if let Some(copy) = copy {
        let label = find_copy_label(&copy);
        return rsx! {
            Link { to: Route::PostPage { id: copy.id }, class: SECOND, "{label}" }
        };
    }
    if !row.is_open {
        return rsx! {};
    }
    let set_carousel = move |()| {
        let has = chosen.peek().has_carousel;
        chosen.write().has_carousel = !has;
    };
    rsx! {
        h2 { class: "mt-3 text-base font-semibold leading-6 text-foreground", "{NEW_TITLE}" }
        ShowChoiceRow { name: "Carousel", detail: format_row(CARDS, row.price), is_chosen: chosen.read().has_carousel, on_choice: set_carousel }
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
    row: CarouselRow,
    new_yes: Option<String>,
) -> Element {
    let new_yes = new_yes.filter(|_| !choice.places.is_empty());
    let label = choice.format_label(row);
    let sum = choice.format_sum(row);
    let left = format_left(row).filter(|_| choice.has_stop(row));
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
