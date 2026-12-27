use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::publish::format_back;
use crate::views::publish::format_sold_out;
use crate::views::publish::STOCK_LABEL;
use crate::views::waiting::waiting_words::build_item;
use crate::views::waiting::waiting_words::format_plan;
use crate::views::waiting::waiting_words::WaitingItem;

pub fn build_sold_out(post: &Post) -> WaitingItem {
    let to = Route::PhonePost {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: format!("Nobody saw your post. {}", format_plan(post)),
        has_problem: true,
        ..build_item(post, format_sold_out(post), (STOCK_LABEL, to))
    }
}

pub fn build_back(post: &Post) -> WaitingItem {
    let to = Route::Places {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: "People can buy it again. Your post is ready".to_string(),
        ..build_item(post, format_back(post), ("Choose a new time", to))
    }
}
