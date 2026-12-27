use crate::api::plan_types::PlanTime;
use crate::api::post_types::Post;
use crate::api::waiting_types::PostTask;
use crate::api::waiting_types::WaitingPost;
use crate::clock::format_clock;
use crate::route::Route;
use crate::views::publish::find_problem_page;
use crate::views::publish::join_places;
use crate::views::publish::CHECK_VIDEO;
use crate::views::waiting::failed_items::build_failed;
use crate::views::waiting::failed_items::build_stopped;
use crate::views::waiting::stock_items::build_back;
use crate::views::waiting::stock_items::build_sold_out;
use crate::views::waiting::yes_items::build_asked;
use crate::views::waiting::yes_items::build_change;
use crate::views::waiting::yes_items::build_missed;
use crate::views::waiting::yes_items::build_yes;

#[derive(Clone, Debug, PartialEq)]
pub struct WaitingItem {
    pub title: String,
    pub detail: String,
    pub label: String,
    pub to: Route,
    pub image: Option<String>,
    pub has_problem: bool,
    pub late: Vec<Post>,
}

pub fn build_item(post: &Post, title: String, (label, to): (&str, Route)) -> WaitingItem {
    WaitingItem {
        title,
        detail: String::new(),
        label: label.to_string(),
        to,
        image: post.product.image_source(),
        has_problem: false,
        late: Vec::new(),
    }
}

pub fn format_plan(post: &Post) -> String {
    let Some(time) = &post.plan_time else {
        return String::new();
    };
    let clock = format_clock(&time.time);
    if post.is_due {
        return format!("The time was {} at {clock}", time.day);
    }
    format!("Planned for {} at {clock}", time.day)
}

fn build_check(row: &WaitingPost) -> WaitingItem {
    let (post, name) = (&row.post, &row.name);
    let (count, label) = match post.claims.len() {
        0 => ("Your video needs".to_string(), CHECK_VIDEO.to_string()),
        1 => (
            "One sentence needs".to_string(),
            "Check one sentence".to_string(),
        ),
        count => (
            format!("{count} sentences need"),
            format!("Check {count} sentences"),
        ),
    };
    let to = find_problem_page(post);
    WaitingItem {
        detail: format!("{count} you. {}", format_plan(post)),
        has_problem: true,
        ..build_item(post, format!("{name} cannot go out yet"), (&label, to))
    }
}

fn build_phone_post(post: &Post, (title, label): (String, &str)) -> WaitingItem {
    let places = join_places(&post.list_hand_places());
    let to = Route::PhonePost {
        id: post.id.clone(),
    };
    WaitingItem {
        detail: format!("This one goes to {places} from your phone"),
        ..build_item(post, title, (label, to))
    }
}

fn build_late(item: WaitingItem, post: &Post) -> WaitingItem {
    let is_late = |time: &&PlanTime| time.day != "today";
    let Some(time) = post.plan_time.as_ref().filter(is_late) else {
        return item;
    };
    WaitingItem {
        detail: format!("Planned for {}. {}", time.day, item.detail),
        late: post
            .send
            .is_late
            .then(|| post.clone())
            .into_iter()
            .collect(),
        ..item
    }
}

fn build_one(row: &WaitingPost) -> WaitingItem {
    let post = &row.post;
    let name = &row.name;
    let time = post.plan_time.as_ref().map(|time| format_clock(&time.time));
    match row.task {
        PostTask::SoldOut => build_sold_out(post),
        PostTask::Back => build_back(post),
        PostTask::Stopped => build_stopped(post, name),
        PostTask::Check => build_check(row),
        PostTask::Write => build_failed(post, name),
        PostTask::Send => {
            let title = format!("It is time to post {name}");
            let item = build_phone_post(post, (title, "Post it from this phone"));
            build_late(item, post)
        }
        PostTask::Today => {
            let title = format!("Post {name} at {}", time.unwrap_or_default());
            build_phone_post(post, (title, "See the picture and the words"))
        }
        PostTask::Yes => build_yes(post, name),
        PostTask::Change => build_change(post, name),
        PostTask::Missed => build_missed(post, name),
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
    let name = &first.name;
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

fn build_late_item(rows: &[&WaitingPost]) -> Vec<WaitingItem> {
    let late: Vec<Post> = rows.iter().map(|row| row.post.clone()).collect();
    let item = rows.first().map(|row| WaitingItem {
        late,
        ..build_one(row)
    });
    item.into_iter().collect()
}

pub fn list_waiting_items(rows: &[WaitingPost]) -> Vec<WaitingItem> {
    let is_ready = |row: &&WaitingPost| row.task == PostTask::Plan;
    let (ready, others): (Vec<_>, Vec<_>) = rows.iter().partition(is_ready);
    let is_late = |row: &&WaitingPost| row.task == PostTask::Send && row.post.send.is_late;
    let (late, others): (Vec<_>, Vec<_>) = others.into_iter().partition(is_late);
    let late = if late.len() < 2 {
        late.into_iter().map(build_one).collect()
    } else {
        build_late_item(&late)
    };
    let (stopped, others): (Vec<_>, Vec<_>) = others
        .into_iter()
        .partition(|row| matches!(row.task, PostTask::SoldOut | PostTask::Stopped));
    let (asked, others): (Vec<_>, Vec<_>) = others
        .into_iter()
        .partition(|row| row.task == PostTask::Yes);
    let items = stopped.into_iter().map(build_one).chain(late);
    let count = asked.len();
    let asked = asked.into_iter().take(1).map(build_one);
    let items = items.chain(asked.map(|item| build_asked(item, count)));
    let items = items.chain(others.into_iter().map(build_one));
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
