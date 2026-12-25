use super::mail_port::Mail;

const MAIL_PAGES: &str = include_str!("mail_pages.tsv");
const HTTP: &str = "http://";
const HTTPS: &str = "https://";

fn read_path(link: &str) -> Option<&str> {
    let address = link.strip_prefix(HTTPS).or(link.strip_prefix(HTTP))?;
    let path = address.find('/').map_or("/", |start| &address[start..]);
    path.split(['?', '#']).next()
}

fn is_same_page(page: &str, path: &str) -> bool {
    let (page, path) = (page.split('/'), path.split('/'));
    page.clone().count() == path.clone().count()
        && page
            .zip(path)
            .all(|(left, right)| left == "{id}" || left == right)
}

pub fn find_unknown_link(mail: &Mail) -> Option<&str> {
    let mut paths = mail.text.split_whitespace().filter_map(read_path);
    paths.find(|path| !MAIL_PAGES.lines().any(|page| is_same_page(page, path)))
}

#[cfg(test)]
#[path = "mail_links_tests.rs"]
mod tests;
