#[cfg(feature = "server")]
pub fn find_page_cookie(name: &str) -> Option<String> {
    use dioxus::fullstack::FullstackContext;

    let context = FullstackContext::current()?;
    let parts = context.parts_mut();
    let lines = parts.headers.get_all("cookie").iter();
    lines
        .filter_map(|line| line.to_str().ok())
        .find_map(|line| find_cookie(line, name).map(String::from))
}

#[cfg(not(feature = "server"))]
pub fn find_page_cookie(_name: &str) -> Option<String> {
    None
}

pub fn has_page_cookie(name: &str, value: &str) -> bool {
    find_page_cookie(name).as_deref() == Some(value)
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
