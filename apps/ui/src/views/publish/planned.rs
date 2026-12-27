use dioxus::prelude::*;

use crate::api::plan_calls::load_plan_week;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::browser_phone::PhoneLook;
use crate::browser_phone::PhoneState;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::load_state::ShowLoadingRows;
use crate::views::phone::use_phone;
use crate::views::phone::ShowPhoneCall;
use crate::views::publish::more_words::has_more_places;
use crate::views::publish::phone_post::ShowPostTurn;
use crate::views::publish::phone_post::TURN_PAGE;
use crate::views::publish::plan_words::format_moment;
use crate::views::publish::plan_words::format_on_day;
use crate::views::publish::plan_words::format_reminder;
use crate::views::publish::plan_words::join_places;
use crate::views::publish::post_loader::use_one_post;
use crate::views::publish::post_loader::use_waiting_exit;
use crate::views::publish::post_loader::ShowNoPost;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::send_state::ShowSendNow;
use crate::views::publish::time_sheet::ShowTimeSheet;
use crate::views::yes::ShowHeldPost;

const MORE: &str = "flex min-h-14 items-center justify-between gap-4 rounded-lg border \
    border-border px-4 py-3 text-base font-semibold text-foreground hover:bg-muted";

#[component]
pub fn ShowPlanned(id: ReadSignal<String>) -> Element {
    use_waiting_exit(id);
    let mut post = use_one_post(id);
    let pages = navigator();
    let found = post();
    let on_change = use_callback(move |changed: Post| {
        if changed.plan.is_none() && changed.posted.is_empty() && !changed.is_stock_waiting() {
            pages.replace(Route::PostPage { id: changed.id });
        } else {
            post.set(Some(Ok(changed)));
        }
    });
    rsx! {
        div { class: TURN_PAGE,
            match found {
                Some(Ok(post)) if post.is_stock_stopped() => rsx! { ShowPostTurn { post, on_change } },
                Some(Ok(post)) if post.is_held() => rsx! { ShowHeldPost { post, on_change } },
                Some(Ok(post)) if post.send.is_sending || post.send.problem.is_some() || post.plan.is_none() || post.is_due => rsx! {
                    ShowPostTurn { post, on_change }
                },
                Some(Ok(post)) => rsx! { ShowPlannedPost { post, on_change } },
                Some(Err(error)) => rsx! { ShowNoPost { error } },
                None => rsx! { ShowNoPost { error: None } },
            }
        }
    }
}

fn format_plan_time(post: &Post) -> (String, String) {
    let Some(time) = &post.plan_time else {
        return (String::new(), String::new());
    };
    let when = format!("{}, {} time", format_moment(time), time.zone_name);
    (format_on_day(&time.day), when)
}

#[component]
pub fn ShowPlannedPost(post: Post, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    let phone = use_phone();
    let week = use_api(|| load_plan_week(0));
    let is_first = matches!(&*week.read(), Some(Ok(week)) if week.is_first);
    let title = if post.is_article() {
        "Your article is planned"
    } else if is_first {
        "Your first post is planned"
    } else {
        "Your post is planned"
    };
    let has_hand_place = !post.list_hand_places().is_empty();
    let look = if has_hand_place {
        phone.read_look()
    } else {
        Some(PhoneLook::default())
    };
    let on_time = move |()| is_open.set(true);
    rsx! {
        match look {
            None => rsx! { ShowLoadingRows {} },
            Some(look) if look.can_offer() => rsx! {
                ShowPhoneCall { post: post.clone(), phone, title, on_time }
            },
            Some(look) => rsx! {
                ShowPlanDetails { post: post.clone(), title, has_phone: look.state == PhoneState::On, on_change, on_time }
            },
        }
        if is_open() {
            ShowTimeSheet { post, on_change, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowPlanDetails(
    post: Post,
    title: &'static str,
    has_phone: bool,
    on_change: EventHandler<Post>,
    on_time: EventHandler<()>,
) -> Element {
    let places = post.plan.as_ref().map(|plan| join_places(&plan.places));
    let places = places.unwrap_or_default();
    let (day, when) = format_plan_time(&post);
    rsx! {
        div { class: "flex flex-col gap-2",
            ShowPostTitle { title }
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "{when}" }
        }
        div { class: "flex gap-4 rounded-lg bg-muted p-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-24" }
            div { class: "flex min-w-0 flex-1 flex-col items-start gap-1",
                p { class: "line-clamp-3 break-words text-lg font-bold leading-[1.625rem] text-foreground", "{format_post_title(&post)}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Post for {places}" }
                button { r#type: "button", class: "min-h-11 cursor-pointer text-base font-semibold text-foreground hover:underline", onclick: move |_| on_time.call(()), "Change the time" }
            }
        }
        section { class: "flex flex-col gap-1",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "What happens {day}" }
            p { class: "text-base leading-6 text-foreground/80", "{format_reminder(&post, has_phone)}" }
        }
        ShowMoreLink { post: post.clone() }
        ShowActionBar {
            ShowMainPart { Link { to: Route::Create {}, class: MAIN, "Plan the next one" } }
            if post.is_fully_auto() {
                ShowSendNow { id: post.id.clone(), on_change }
            } else {
                a { href: "/api/v1/posts/{post.id}/calendar", class: SECOND, download: "kilat-post.ics", "Add it to my calendar" }
            }
            Link { to: Route::Publish {}, class: TEXT_LINK, "See my week" }
        }
    }
}

#[component]
fn ShowMoreLink(post: Post) -> Element {
    if !has_more_places(&post) {
        return rsx! {};
    }
    rsx! {
        Link { to: Route::MorePlaces { id: post.id }, class: MORE,
            "Post this idea in more places"
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}
