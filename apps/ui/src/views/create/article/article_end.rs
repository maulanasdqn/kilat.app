use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::BlogSite;
use crate::api::plan_calls::save_places;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::find_next_page;
use crate::views::create::PriceTurn;
use crate::views::create::ShowPriceButton;
use crate::views::create::ShowWaitingActions;
use crate::views::create::MAIN;
use crate::views::yes::ASK_LABEL;

const MAIN_LINK: &str = "grid h-14 w-full place-items-center rounded-lg bg-primary text-base \
    font-semibold text-primary-foreground hover:bg-primary/85";
const PLAN: &str = "Plan this article";

fn find_live_link(post: &Post) -> Option<String> {
    let mut links = post.posted.iter().rev();
    links.find_map(|row| row.link.clone())
}

#[component]
pub fn ShowArticleEnd(post: Post, price: PriceTurn, on_check: EventHandler<()>) -> Element {
    let is_waiting = use_session().is_brand_waiting();
    let count = post.claims.len();
    if is_waiting {
        return rsx! { ShowWaitingActions { post, video: None } };
    }
    let label = if count == 1 {
        "Check one sentence".to_string()
    } else {
        format!("Check {count} sentences")
    };
    rsx! {
        ShowActionBar { class: "gap-1",
            ShowMainPart {
                if count > 0 {
                    button { r#type: "button", class: MAIN, onclick: move |_| on_check.call(()), "{label}" }
                } else if post.is_price_old {
                    ShowProblemBox { attempt: price.attempt }
                    ShowPriceButton { id: post.id.clone(), turn: price, class: MAIN }
                } else {
                    ShowArticleStep { post }
                }
            }
        }
    }
}

#[component]
fn ShowArticleStep(post: Post) -> Element {
    if post.plan.is_some() {
        let (to, label) = find_next_page(&post);
        return rsx! { Link { to, class: MAIN_LINK, "{label}" } };
    }
    if let Some(link) = find_live_link(&post) {
        return rsx! {
            a { href: "{link}", target: "_blank", rel: "noopener", class: MAIN_LINK, "Open the article" }
        };
    }
    rsx! { ShowPlanButton { id: post.id } }
}

fn use_plan_tap(attempt: Attempt, id: String, can_post: bool) -> Callback<()> {
    let pages = navigator();
    use_callback(move |()| {
        let id = id.clone();
        attempt.start(async move {
            save_places(&id, &[PostPlace::Wordpress]).await?;
            pages.push(if can_post {
                Route::Planned { id }
            } else {
                Route::ConnectBlog { post: id }
            });
            Ok(())
        });
    })
}

#[component]
fn ShowPlanButton(id: String) -> Element {
    let blog = use_api(load_blog);
    let site = blog.read().clone().and_then(Result::ok);
    let attempt = use_attempt();
    let can_post = site.as_ref().is_some_and(BlogSite::can_post);
    let on_plan = use_plan_tap(attempt, id, can_post);
    let label = if use_session().must_get_yes() {
        ASK_LABEL
    } else {
        PLAN
    };
    if site.as_ref().is_some_and(|site| !site.is_open) {
        return rsx! {
            p { class: "text-center text-base leading-6 text-muted-foreground", "Copy the text, and paste it in your website" }
        };
    }
    rsx! {
        ShowProblemBox { attempt }
        button { r#type: "button", class: MAIN, disabled: site.is_none() || attempt.is_running(), onclick: move |_| on_plan.call(()), "{label}" }
    }
}
