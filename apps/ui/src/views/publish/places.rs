use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::BlogSite;
use crate::api::plan_calls::load_plan_week;
use crate::api::plan_calls::save_places;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::device_words::ShowDeviceWords;
use crate::views::publish::plan_words::format_continue;
use crate::views::publish::plan_words::format_long_words;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::use_waiting_exit;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::yes::ASK_LABEL;

pub const REMINDED: &str = "We remind you, and you post it from your phone. No login needed";
const AUTO: &str = "Goes out by itself";
const MISSING_LOGIN: &str = "Goes out by itself, after you log in to WordPress one time";
pub const BY_HAND: &str = "You post it from your phone. No login needed";

pub fn find_blog_detail(place: PostPlace, site: &BlogSite) -> Option<&'static str> {
    if place != PostPlace::Wordpress || !site.is_open {
        return None;
    }
    Some(if site.can_post() { AUTO } else { MISSING_LOGIN })
}

fn find_auto_detail(place: PostPlace, (post, site): (&Post, &BlogSite)) -> Option<&'static str> {
    find_blog_detail(place, site).filter(|_| post.moved.is_none())
}

fn find_first_places(post: &Post, last: &[PostPlace]) -> Vec<PostPlace> {
    if let Some(plan) = &post.plan {
        return plan.places.clone();
    }
    if post.is_article() {
        return vec![PostPlace::Wordpress];
    }
    let used = |place: &PostPlace| post.posted.iter().any(|row| row.place == *place);
    let used: Vec<PostPlace> = PostPlace::ALL.into_iter().filter(used).collect();
    if !used.is_empty() {
        return used;
    }
    if last.is_empty() {
        return vec![PostPlace::Instagram];
    }
    last.to_vec()
}

fn list_form_places(post: &Post, mut places: Vec<PostPlace>) -> Vec<PostPlace> {
    places.retain(|place| !post.is_article() || *place == PostPlace::Wordpress);
    places
}

fn get_page_label(post: &Post) -> &'static str {
    if post.is_article() {
        "Your article"
    } else {
        "Your post"
    }
}

pub fn set_place(places: &mut Vec<PostPlace>, place: PostPlace) {
    if places.contains(&place) {
        places.retain(|other| *other != place);
    } else {
        places.push(place);
    }
}

#[component]
pub fn ShowPlaces(id: ReadSignal<String>) -> Element {
    use_waiting_exit(id);
    let post = use_one_post(id);
    let week = use_api(|| load_plan_week(0));
    let blog = use_api(load_blog);
    let site = blog.read().clone().map(Result::unwrap_or_default);
    let answer = (post(), week.read().clone(), site);
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            match answer {
                (Some(Ok(post)), Some(Ok(week)), Some(site)) => rsx! {
                    ShowPlaceForm { site, first: find_first_places(&post, &week.last_places), can_remind: week.can_remind, post }
                },
                (Some(Err(error)), ..) | (_, Some(Err(error)), _) => rsx! { ShowNoPost { error } },
                _ => rsx! { ShowNoPost { error: None } },
            }
        }
    }
}

fn format_plan_label(must_get_yes: bool, places: &[PostPlace]) -> String {
    if must_get_yes {
        return ASK_LABEL.to_string();
    }
    format_continue(places)
}

#[component]
fn ShowPlaceForm(post: Post, site: BlogSite, first: Vec<PostPlace>, can_remind: bool) -> Element {
    let mut chosen = use_signal(|| first);
    let attempt = use_attempt();
    let pages = navigator();
    let id = post.id.clone();
    let must_connect = !site.can_post() && post.moved.is_none();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let (id, places) = (id.clone(), chosen());
        attempt.start(async move {
            save_places(&id, &places).await?;
            pages.replace(if must_connect && places.contains(&PostPlace::Wordpress) {
                Route::ConnectBlog { post: id }
            } else {
                Route::Planned { id }
            });
            Ok(())
        });
    };
    let detail = if can_remind { REMINDED } else { BY_HAND };
    let label = format_plan_label(use_session().must_get_yes(), &chosen.read());
    rsx! {
        ShowBackLink { to: Route::PostPage { id: post.id.clone() }, label: get_page_label(&post) }
        div { class: "flex flex-col gap-2",
            ShowPostTitle { title: "Where do you want to post?" }
            p { class: "text-base leading-6 text-muted-foreground", "Choose one or more. You can change it for each post" }
        }
        form { class: "flex flex-1 flex-col gap-3", onsubmit: save,
            for place in list_form_places(&post, PostPlace::list_open(site.is_open, &chosen.read())) {
                ShowPlaceRow { key: "{place.get_name()}", place, detail: find_auto_detail(place, (&post, &site)).unwrap_or(detail), problem: format_long_words(place, &post), is_chosen: chosen.read().contains(&place), on_choice: move |place| set_place(&mut chosen.write(), place) }
            }
            ShowActionBar { class: "mt-3 gap-3",
                ShowMainPart {
                    ShowProblemBox { attempt }
                    button { r#type: "submit", class: MAIN, disabled: chosen.read().is_empty() || attempt.is_running(), "{label}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowPlaceRow(
    place: PostPlace,
    detail: String,
    problem: Option<String>,
    is_chosen: bool,
    on_choice: EventHandler<PostPlace>,
) -> Element {
    rsx! {
        ShowChoiceRow { name: place.get_name(), detail, problem, is_chosen, on_choice: move |()| on_choice.call(place) }
    }
}

#[component]
pub fn ShowChoiceRow(
    name: &'static str,
    detail: String,
    problem: Option<String>,
    is_chosen: bool,
    on_choice: EventHandler<()>,
) -> Element {
    let (look, mark) = if is_chosen {
        (
            "border-primary",
            "border-primary bg-primary text-primary-foreground",
        )
    } else {
        ("border-transparent", "border-foreground/40")
    };
    rsx! {
        label { class: "relative flex cursor-pointer items-center gap-4 rounded-lg border-2 bg-muted p-4 focus-within:ring-2 focus-within:ring-ring {look}",
            span { class: "min-w-0 flex-1",
                span { class: "block text-lg font-bold leading-7 text-foreground", "{name}" }
                span { class: "block text-[0.9375rem] leading-[1.375rem] text-muted-foreground", ShowDeviceWords { text: detail } }
                if let Some(problem) = problem {
                    span { class: "mt-1 block text-[0.9375rem] leading-[1.375rem] text-warning", "{problem}" }
                }
            }
            input { class: "sr-only", r#type: "checkbox", aria_label: "{name}", checked: is_chosen, onchange: move |_| on_choice.call(()) }
            span { class: "grid size-7 shrink-0 place-items-center rounded-md border-2 {mark}", aria_hidden: true,
                if is_chosen { ShowIcon { name: IconName::Check, class: "size-5" } }
            }
        }
    }
}

#[cfg(test)]
#[path = "places_tests.rs"]
mod tests;
