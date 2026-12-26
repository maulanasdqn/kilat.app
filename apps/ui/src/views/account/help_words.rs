use crate::api::work_calls::HelpRequest;
use crate::route::Route;

pub const MISSING_TEXT: &str = "Write what happened first";

#[derive(Clone, Debug, PartialEq)]
pub struct QuickAnswer {
    pub question: &'static str,
    pub steps: &'static [&'static str],
    pub link: (&'static str, Route),
}

impl HelpRequest {
    pub fn build(text: String, from: &str) -> Self {
        let page = Some(from.to_string()).filter(|page| !page.is_empty());
        Self {
            text,
            post_id: find_post_id(from),
            page,
        }
    }
}

pub fn format_help_note(from: &str) -> &'static str {
    if from.is_empty() {
        "We also get your brand and your browser. We never see your password"
    } else if find_post_id(from).is_some() {
        "We also get this post, your brand and your browser. We never see your password"
    } else {
        "We also get your brand, the page and your browser. We never see your password"
    }
}

pub fn find_help_page(route: &Route) -> String {
    if let Route::Help { from } = route {
        return from.clone();
    }
    let address = route.to_string();
    let path = address.split('?').next();
    path.unwrap_or_default().to_string()
}

pub fn find_post_id(from: &str) -> Option<String> {
    match from.parse::<Route>().ok()? {
        Route::PostPage { id }
        | Route::AgainCheck { id }
        | Route::VideoPage { id }
        | Route::VideoFilePage { id }
        | Route::PhonePost { id }
        | Route::Places { id }
        | Route::MorePlaces { id }
        | Route::Planned { id } => Some(id),
        _ => None,
    }
}

fn build_late_link(late: &[String]) -> (&'static str, Route) {
    match late {
        [] => ("Open Publish", Route::Publish {}),
        [id] => ("Open the late post", Route::PhonePost { id: id.clone() }),
        _ => ("Open the late posts", Route::LateList {}),
    }
}

pub fn list_quick_answers(from: &str, late: &[String], has_plan: bool) -> Vec<QuickAnswer> {
    let words_link = find_post_id(from).map_or(("Open your posts", Route::Create {}), |id| {
        ("Open this post", Route::PostPage { id })
    });
    let mut answers = vec![
        QuickAnswer {
            question: "My post did not go out",
            steps: &[
                "On WordPress, kilat posts for you. For the other places, kilat reminds you \
                    and you post it",
                "Open the post",
                "Post it now, or move it to a new day",
            ],
            link: build_late_link(late),
        },
        QuickAnswer {
            question: "The words or the price are wrong",
            steps: &[
                "Open the post, and tap the words",
                "Write the correct words or the correct price",
            ],
            link: words_link,
        },
    ];
    if has_plan {
        answers.push(QuickAnswer {
            question: "Change or cancel my plan",
            steps: &[
                "Open \u{201c}Plan and credits\u{201d}",
                "Choose another plan, or cancel",
                "After a cancel, your plan works until the end of the time that you paid for",
            ],
            link: ("Plan and credits", Route::Credits {}),
        });
    }
    answers
}

#[cfg(test)]
#[path = "help_words_tests.rs"]
mod tests;
