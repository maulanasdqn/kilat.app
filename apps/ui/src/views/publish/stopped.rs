use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::start_delivery;
use crate::api::blog_calls::stop_delivery;
use crate::api::plan_types::PlanTime;
use crate::api::post_types::Post;
use crate::api::send_types::SendProblem;
use crate::api::session::use_api;
use crate::clock::format_clock;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::format::format_noun_count;
use crate::views::own_brands::ShowBrandLine;
use crate::views::publish::device_words::ShowDeviceWords;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::SECOND;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::time_sheet::ShowTimeSheet;

pub fn format_send_problem(problem: SendProblem) -> (&'static str, &'static str) {
    match problem {
        SendProblem::Login => (
            "WordPress asks you to log in again",
            "This happens after a new password, or when somebody deletes the app password",
        ),
        SendProblem::Rights => (
            "Your WordPress user cannot publish posts",
            "Log in with an author, an editor, or an administrator",
        ),
        SendProblem::Blocked => (
            "Your site blocked this post",
            "Ask the person who made your site to let kilat post. Your other posts stay in the plan",
        ),
        SendProblem::Refused | SendProblem::Gone => (
            "WordPress did not take the post",
            "Try again. If it stops again, post it from this phone",
        ),
        SendProblem::Silent => (
            "Your site did not answer",
            "kilat tried 3 times. Open your site to see if it works, and then try again",
        ),
        SendProblem::Picture => (
            "WordPress did not take the picture",
            "Your site possibly takes only small files. Try again, or post it from this phone",
        ),
        SendProblem::Late => (
            "The time was more than a day ago",
            "kilat does not post old words by itself. Read them first",
        ),
    }
}

fn format_past(time: &PlanTime) -> String {
    format!("{} at {}", time.day, format_clock(&time.time))
}

fn format_others(count: i64) -> Option<String> {
    let others = count - 1;
    let verb = if others == 1 { "goes" } else { "go" };
    let posts = format_noun_count(others, "more post");
    (others > 0).then(|| format!("{posts} {verb} to WordPress"))
}

#[component]
pub fn ShowStoppedPost(post: Post, problem: SendProblem, on_change: EventHandler<Post>) -> Element {
    let blog = use_api(load_blog);
    let site = blog.read().clone().and_then(Result::ok);
    let others = site.and_then(|site| format_others(site.planned_count));
    let others = others.filter(|_| problem.is_login());
    let (reason, detail) = format_send_problem(problem);
    let when = post.plan_time.as_ref().map(format_past).unwrap_or_default();
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-2",
            ShowBrandLine {}
            h1 { class: "{TITLE} break-words", "“{format_post_title(&post)}” did not go out" }
            p { class: "text-base leading-6 text-muted-foreground", "Your post is safe. Nobody saw half a post" }
        }
        div { class: "flex items-center gap-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-24" }
            div { class: "min-w-0 flex-1",
                p { class: "text-base font-semibold leading-6 text-foreground", "Post for WordPress" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Planned for {when}" }
            }
        }
        div { role: "status", class: "flex flex-col gap-1 rounded-lg bg-muted p-4",
            p { class: "text-lg font-bold leading-7 text-warning", "{reason}" }
            p { class: "text-base leading-6 text-foreground/80", ShowDeviceWords { text: detail } }
        }
        if let Some(others) = others {
            div { class: "flex flex-col gap-1",
                p { class: "text-lg font-bold leading-7 text-foreground", "{others}" }
                p { class: "text-base leading-6 text-muted-foreground", "Log in one time, and they go out as planned" }
            }
        }
        ShowStoppedActions { post, problem, on_change }
    }
}

#[component]
fn ShowStoppedActions(post: Post, problem: SendProblem, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let mut is_open = use_signal(|| false);
    let id = post.id.clone();
    let stop = move |_| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(stop_delivery(&id).await?);
            Ok(())
        });
    };
    rsx! {
        ShowActionBar {
            ShowProblemBox { attempt }
            ShowMainPart { ShowStoppedMain { id: post.id.clone(), problem, attempt, on_change } }
            button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: stop, ShowDeviceWords { text: "Post it from this phone" } }
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| is_open.set(true), "Choose another time" }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowStoppedMain(
    id: String,
    problem: SendProblem,
    attempt: Attempt,
    on_change: EventHandler<Post>,
) -> Element {
    if problem.is_login() {
        return rsx! {
            Link { to: Route::ConnectBlog { post: id }, class: MAIN, "Log in and post it now" }
        };
    }
    let start = move |_| {
        let id = id.clone();
        attempt.start(async move {
            on_change.call(start_delivery(&id).await?);
            Ok(())
        });
    };
    let label = if problem == SendProblem::Late {
        "Post it now"
    } else {
        "Try again now"
    };
    rsx! {
        button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "{label}" }
    }
}

#[cfg(test)]
#[path = "stopped_tests.rs"]
mod tests;
