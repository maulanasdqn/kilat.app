use dioxus::prelude::*;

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
    line.split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .any(|(name, value)| ["kilat_session", "kilat-login"].contains(&name) && !value.is_empty())
}

#[cfg(test)]
#[path = "first_look_tests.rs"]
mod tests;
