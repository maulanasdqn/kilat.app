use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::waiting::waiting_words::build_item;
use crate::views::waiting::waiting_words::format_plan;
use crate::views::waiting::waiting_words::WaitingItem;

fn build_plan_page(post: &Post) -> Route {
    Route::Planned {
        id: post.id.clone(),
    }
}

pub fn build_change(post: &Post, name: &str) -> WaitingItem {
    let wish = post.find_wish().unwrap_or_default();
    let to = Route::PostPage {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: format!(
            "{} says: “{wish}”",
            post.find_guest().unwrap_or("The owner")
        ),
        ..build_item(post, format!("{name} needs a change"), ("Change it", to))
    }
}

pub fn build_yes(post: &Post, name: &str) -> WaitingItem {
    let title = format!("{name} waits for your yes");
    WaitingItem {
        detail: format_plan(post),
        ..build_item(post, title, ("Read the post", Route::AskedPosts {}))
    }
}

pub fn build_missed(post: &Post, name: &str) -> WaitingItem {
    let title = format!("{name} got no yes in time");
    WaitingItem {
        detail: "It does not go out before you choose a new day".to_string(),
        has_problem: true,
        ..build_item(post, title, ("Choose a new day", build_plan_page(post)))
    }
}

pub fn build_asked(item: WaitingItem, count: usize) -> WaitingItem {
    if count < 2 {
        return item;
    }
    WaitingItem {
        title: format!("{count} posts wait for your yes"),
        label: "Read them".to_string(),
        ..item
    }
}
