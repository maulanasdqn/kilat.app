#[cfg(feature = "server")]
pub fn has_page_cookie(name: &str, value: &str) -> bool {
    use dioxus::fullstack::FullstackContext;

    let Some(context) = FullstackContext::current() else {
        return false;
    };
    let parts = context.parts_mut();
    let lines = parts.headers.get_all("cookie").iter();
    lines
        .filter_map(|line| line.to_str().ok())
        .any(|line| find_cookie(line, name) == Some(value))
}

#[cfg(not(feature = "server"))]
pub fn has_page_cookie(_name: &str, _value: &str) -> bool {
    false
}

#[cfg(any(feature = "server", test))]
pub fn find_cookie<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, value)| *key == name && !value.is_empty())
        .map(|(_, value)| value)
}

#[cfg(test)]
#[path = "page_cookies_tests.rs"]
mod tests;
