use crate::api::post_types::Post;
use crate::api::waiting_types::PostTask;
use crate::api::waiting_types::WaitingPost;
use crate::clock::format_clock;
use crate::route::Route;
use crate::views::create::format_post_title;
use crate::views::publish::join_places;

const LONGEST_NAME: usize = 48;

#[derive(Clone, Debug, PartialEq)]
pub struct WaitingItem {
    pub title: String,
    pub detail: String,
    pub label: String,
    pub to: Route,
    pub image: Option<String>,
    pub has_problem: bool,
}

pub fn format_post_name(post: &Post) -> String {
    let title = format_post_title(post);
    let title = title.trim().trim_end_matches('.');
    if title.chars().count() <= LONGEST_NAME {
        return format!("“{title}”");
    }
    let start: String = title.chars().take(LONGEST_NAME).collect();
    let end = start.rfind(' ').unwrap_or(start.len());
    let start = start[..end].trim_end_matches([',', '.', ':', ';', ' ']);
    format!("“{start}…”")
}

fn build_item(post: &Post, title: String, (label, to): (&str, Route)) -> WaitingItem {
    WaitingItem {
        title,
        detail: String::new(),
        label: label.to_string(),
        to,
        image: post.product.image_source(),
        has_problem: false,
    }
}

fn build_check(post: &Post, name: &str) -> WaitingItem {
    let (count, label) = match post.claims.len() {
        1 => (
            "One sentence needs".to_string(),
            "Check one sentence".to_string(),
        ),
        count => (
            format!("{count} sentences need"),
            format!("Check {count} sentences"),
        ),
    };
    let time = post.plan_time.as_ref();
    let time = time.map(|time| format!("{} at {}", time.day, format_clock(&time.time)));
    let to = Route::PostPage {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: format!("{count} you. Planned for {}", time.unwrap_or_default()),
        has_problem: true,
        ..build_item(post, format!("{name} cannot go out yet"), (&label, to))
    }
}

fn build_phone_post(post: &Post, (title, label): (String, &str)) -> WaitingItem {
    let places = post.plan.as_ref().map(|plan| join_places(&plan.places));
    let to = Route::PhonePost {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: format!(
            "This one goes to {} from your phone",
            places.unwrap_or_default()
        ),
        ..build_item(post, title, (label, to))
    }
}

fn build_failed(post: &Post, name: &str) -> WaitingItem {
    let to = Route::PostPage {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: "kilat could not write this post. Your choice is saved".to_string(),
        has_problem: true,
        ..build_item(post, format!("{name} has no words yet"), ("Try again", to))
    }
}

fn build_one(row: &WaitingPost) -> WaitingItem {
    let post = &row.post;
    let name = format_post_name(post);
    let time = post.plan_time.as_ref().map(|time| format_clock(&time.time));
    match row.task {
        PostTask::Check => build_check(post, &name),
        PostTask::Write => build_failed(post, &name),
        PostTask::Send => {
            let title = format!("It is time to post {name}");
            build_phone_post(post, (title, "Post it from this phone"))
        }
        PostTask::Today => {
            let title = format!("Post {name} at {}", time.unwrap_or_default());
            build_phone_post(post, (title, "See the picture and the words"))
        }
        PostTask::Plan => WaitingItem {
            detail: "Choose when it goes out".to_string(),
            ..build_item(
                post,
                format!("{name} is ready"),
                ("Plan it", Route::Review {}),
            )
        },
    }
}

fn build_ready(rows: &[&WaitingPost]) -> Option<WaitingItem> {
    let (first, others) = rows.split_first()?;
    let item = build_one(first);
    let name = format_post_name(&first.post);
    let title = match others.len() {
        0 => return Some(item),
        1 => format!("{name} and 1 more post are ready"),
        count => format!("{name} and {count} more posts are ready"),
    };
    Some(WaitingItem {
        title,
        detail: "Choose when they go out".to_string(),
        label: "Plan them".to_string(),
        ..item
    })
}

pub fn list_waiting_items(rows: &[WaitingPost]) -> Vec<WaitingItem> {
    let is_ready = |row: &&WaitingPost| row.task == PostTask::Plan;
    let (ready, others): (Vec<_>, Vec<_>) = rows.iter().partition(is_ready);
    let items = others.into_iter().map(build_one);
    items.chain(build_ready(&ready)).collect()
}

pub fn format_waiting_title(count: usize) -> String {
    match count {
        0 => "Nothing needs you".to_string(),
        1 => "1 thing needs you".to_string(),
        count => format!("{count} things need you"),
    }
}

#[cfg(test)]
#[path = "waiting_words_tests.rs"]
mod tests;
