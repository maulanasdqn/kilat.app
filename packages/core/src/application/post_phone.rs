use super::post_mail::{build_subject, format_check};
use super::stock_mail::{format_sold_out, SAFE_STOP};
use crate::domain::phone::PhoneMessage;
use crate::domain::post::Post;
use crate::domain::post_calendar::join_place_names;
use crate::domain::post_waiting::{PostTask, WaitingPost};

pub fn build_phone_message(post: &Post, brand: &str) -> PhoneMessage {
    let places = join_place_names(&post.list_hand_places());
    let title = if post.is_stock_stopped() {
        format_sold_out(post)
    } else {
        format!("time to post on {places}")
    };
    let title = build_subject(brand, &title);
    let (task, text) = if post.is_stock_stopped() {
        (PostTask::SoldOut, SAFE_STOP.to_string())
    } else if post.has_open_claim() {
        (PostTask::Check, format_check(post))
    } else {
        (PostTask::Send, post.format_short_title())
    };
    let post = post.clone();
    let tag = post.id.to_string();
    PhoneMessage {
        title,
        text,
        path: WaitingPost { task, post }.build_path(),
        tag,
    }
}

#[cfg(test)]
#[path = "post_phone_tests.rs"]
mod tests;
