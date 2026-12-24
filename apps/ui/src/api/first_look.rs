use dioxus::prelude::*;

#[cfg(any(feature = "server", test))]
use crate::api::page_cookies::find_cookie;

pub fn use_first_look() -> bool {
    use_server_cached(is_new_visitor)
}

#[cfg(feature = "server")]
fn is_new_visitor() -> bool {
    use dioxus::fullstack::FullstackContext;

    let Some(context) = FullstackContext::current() else {
        return false;
    };
    let parts = context.parts_mut();
    let lines = parts.headers.get_all("cookie").iter();
    !lines
        .filter_map(|line| line.to_str().ok())
        .any(has_login_cookie)
}

#[cfg(not(feature = "server"))]
fn is_new_visitor() -> bool {
    false
}

#[cfg(any(feature = "server", test))]
fn has_login_cookie(line: &str) -> bool {
    let mut names = ["kilat_session", "kilat-login"].iter();
    names.any(|name| find_cookie(line, name).is_some())
}

#[cfg(test)]
#[path = "first_look_tests.rs"]
mod tests;
