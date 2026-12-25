use dioxus::prelude::*;

use crate::api::blog_calls::save_blog_login;
use crate::api::blog_calls::BlogPassword;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::browser::hide_address_values;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::log_in::ShowLogInForm;
use crate::views::blog::find_page_after;
use crate::views::load_state::ShowSplashScreen;
use crate::views::publish::MAIN;

const REFUSED: &str = "WordPress did not connect";
const REFUSED_DETAIL: &str = "You said no in WordPress, or the login is too old. Nothing changed";

fn read_address_value(value: &str) -> String {
    value.replace('+', " ")
}

#[component]
pub fn ShowConnectedBlog(
    turn: String,
    post: String,
    user_login: String,
    password: String,
) -> Element {
    let login = use_hook(|| BlogPassword {
        address: String::new(),
        user: read_address_value(&user_login),
        password: read_address_value(&password),
    });
    let (turn, post) = use_hook(|| (turn, post));
    use_effect(hide_address_values);
    match (use_session().visit)() {
        Visit::Person(_) => rsx! { ShowLoginTurn { start: turn, post, login } },
        Visit::Visitor => rsx! {
            ShowLogInForm { title: "Log in to connect WordPress", on_done: move |()| {} }
        },
        Visit::Loading | Visit::Failed(_) => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowLoginTurn(start: String, post: String, login: BlogPassword) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let pages = navigator();
    let next = find_page_after(&post);
    use_hook(move || {
        attempt.start(async move {
            if start.is_empty() || login.password.is_empty() {
                return Err(Problem::build(REFUSED, REFUSED_DETAIL));
            }
            save_blog_login(&start, &login).await?;
            toasts.show(IconName::CircleCheck, "WordPress is connected");
            pages.replace(next);
            Ok(())
        });
    });
    let Some(problem) = attempt.find_problem() else {
        return rsx! { ShowSplashScreen {} };
    };
    rsx! {
        ShowAccountFrame {
            title: problem.title,
            detail: problem.detail,
            actions: rsx! {
                Link { to: Route::ConnectBlog { post: post.clone() }, class: MAIN, "Try again" }
                Link { to: find_page_after(&post), class: TEXT_LINK, if post.is_empty() { "Open Settings" } else { "Post by hand for now" } }
            },
        }
    }
}

#[cfg(test)]
#[path = "connected_tests.rs"]
mod tests;
