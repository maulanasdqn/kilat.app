use crate::route::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorWords {
    pub title: &'static str,
    pub detail: &'static str,
}

const POST_WORDS: DoorWords = DoorWords {
    title: "Log in to see your post",
    detail: "Your post opens after that.",
};

const WRITE_WORDS: DoorWords = DoorWords {
    title: "Log in to write your post",
    detail: "Your page opens after that.",
};

const POSTS_WORDS: DoorWords = DoorWords {
    title: "Log in to see your posts",
    detail: "Your posts open after that.",
};

const PLAN_WORDS: DoorWords = DoorWords {
    title: "Log in to see the plans",
    detail: "The plans open after that.",
};

const BILL_WORDS: DoorWords = DoorWords {
    title: "Log in to see your payment",
    detail: "Your payment opens after that.",
};

const NEWS_WORDS: DoorWords = DoorWords {
    title: "Log in to see what changed",
    detail: "The page opens after that.",
};

const START_WORDS: DoorWords = DoorWords {
    title: "Log in to start with your website",
    detail: "The first step opens after that.",
};

const RESULT_WORDS: DoorWords = DoorWords {
    title: "Log in to see your results",
    detail: "Your results open after that.",
};

const PROJECT_WORDS: DoorWords = DoorWords {
    title: "Log in to see your projects",
    detail: "Your projects open after that.",
};

const SEARCH_WORDS: DoorWords = DoorWords {
    title: "Log in to see your search",
    detail: "Your search opens after that.",
};

const EMAIL_WORDS: DoorWords = DoorWords {
    title: "Log in to use your new email",
    detail: "Log in with your old email one more time.",
};

const SETTINGS_WORDS: DoorWords = DoorWords {
    title: "Log in to see your settings",
    detail: "Your settings open after that.",
};

fn is_project_page(route: &Route) -> bool {
    matches!(
        route,
        Route::Projects {}
            | Route::NewProject {}
            | Route::Project { .. }
            | Route::ProjectStatuses { .. }
            | Route::ProjectEmails { .. }
            | Route::ProjectRequests { .. }
            | Route::ProjectAnswer { .. }
    )
}

fn is_settings_page(route: &Route) -> bool {
    matches!(
        route,
        Route::Settings {}
            | Route::Help { .. }
            | Route::Reminders { .. }
            | Route::OwnAccount {}
            | Route::OwnWork {}
            | Route::SecondStepPage {}
            | Route::Devices {}
            | Route::LeaveAccount {}
            | Route::Credits {}
            | Route::CancelPlan {}
            | Route::ConnectBlog { .. }
            | Route::BrandChoice {}
            | Route::OwnBrands { .. }
            | Route::OwnBrand { .. }
            | Route::BrandFacts { .. }
            | Route::Team {}
            | Route::NewBrand {}
    )
}

fn is_posts_page(route: &Route) -> bool {
    matches!(
        route,
        Route::PostList { .. }
            | Route::Publish {}
            | Route::Review {}
            | Route::Waiting {}
            | Route::LateDays {}
            | Route::LateList {}
            | Route::WeekIdeas {}
            | Route::WeekWriting {}
            | Route::Weekly {}
            | Route::AskedPosts {}
    )
}

pub fn find_door_words(route: &Route) -> Option<DoorWords> {
    match route {
        Route::PostPage { .. }
        | Route::AgainCheck { .. }
        | Route::VideoPage { .. }
        | Route::VideoFilePage { .. }
        | Route::PhonePost { .. }
        | Route::Places { .. }
        | Route::MorePlaces { .. }
        | Route::Planned { .. } => Some(POST_WORDS),
        Route::OpenBrand { to, .. } if to.starts_with("/create") => Some(WRITE_WORDS),
        Route::OpenBrand { to, .. } if to.starts_with("/publish") => Some(POSTS_WORDS),
        Route::OpenBrand { to, .. } if to.starts_with("/settings") => Some(SETTINGS_WORDS),
        Route::OpenBrand { .. } => Some(NEWS_WORDS),
        Route::Create {}
        | Route::StartPost { .. }
        | Route::OwnPost { .. }
        | Route::LikePost { .. }
        | Route::AnswerPost { .. }
        | Route::AskedIdea {} => Some(WRITE_WORDS),
        route if is_posts_page(route) => Some(POSTS_WORDS),
        Route::Plans {}
        | Route::BrandPlans {}
        | Route::EmptyCredits { .. }
        | Route::TrialEnd {} => Some(PLAN_WORDS),
        Route::LateBillPage {} | Route::NewCard {} | Route::Paid {} => Some(BILL_WORDS),
        route if is_settings_page(route) => Some(SETTINGS_WORDS),
        Route::Results { .. } | Route::OneResult { .. } => Some(RESULT_WORDS),
        route if is_project_page(route) => Some(PROJECT_WORDS),
        Route::Welcome {} => Some(START_WORDS),
        Route::Looking { .. } => Some(SEARCH_WORDS),
        Route::NewEmail { .. } => Some(EMAIL_WORDS),
        _ => None,
    }
}

#[cfg(test)]
#[path = "page_door_tests.rs"]
mod tests;
