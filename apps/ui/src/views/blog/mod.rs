mod blog_card;
mod connect;
mod connected;
mod password_form;

pub use blog_card::ShowBlogCard;
pub use connect::ShowConnectBlog;
pub use connected::ShowConnectedBlog;

use crate::route::Route;

pub fn find_page_after(post: &str) -> Route {
    if post.is_empty() {
        return Route::Settings {};
    }
    Route::Planned {
        id: post.to_string(),
    }
}
