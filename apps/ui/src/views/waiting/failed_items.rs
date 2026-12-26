use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::publish::format_send_problem;
use crate::views::waiting::waiting_words::build_item;
use crate::views::waiting::waiting_words::WaitingItem;

pub fn build_failed(post: &Post, name: &str) -> WaitingItem {
    let to = Route::PostPage {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: "kilat could not write this post. Your choice is saved".to_string(),
        has_problem: true,
        ..build_item(post, format!("{name} has no words yet"), ("Try again", to))
    }
}

pub fn build_stopped(post: &Post, name: &str) -> WaitingItem {
    let reason = post
        .send
        .problem
        .map(|problem| format_send_problem(problem).0);
    let reason = reason.unwrap_or("WordPress did not take the post");
    let to = Route::PhonePost {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: format!("{reason}. Your post is safe"),
        has_problem: true,
        ..build_item(
            post,
            format!("{name} did not go out"),
            ("See what to do", to),
        )
    }
}
