use crate::api::post_types::Post;

pub const STOCK_LABEL: &str = "See what you can do";

pub fn format_sold_out(post: &Post) -> String {
    format!("{} is sold out", post.product.title)
}

pub fn format_back(post: &Post) -> String {
    format!("{} is back", post.product.title)
}

pub fn format_wait_help(post: &Post) -> String {
    format!(
        "kilat looks at your shop each day. We send you an email when {} is back, \
        and you pick a new time",
        post.product.title
    )
}

pub fn find_stock_line(post: &Post) -> Option<String> {
    if post.is_stock_stopped() {
        return Some(format_sold_out(post));
    }
    if post.is_stock_waiting() {
        return Some(format!("Waits until {} is back", post.product.title));
    }
    post.is_stock_back().then(|| format_back(post))
}

#[cfg(test)]
#[path = "stock_words_tests.rs"]
mod tests;
