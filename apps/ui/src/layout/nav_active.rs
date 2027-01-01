use std::mem::discriminant;

use crate::layout::nav::NavEntry;
use crate::route::Route;

fn is_discover_route(route: &Route) -> bool {
    matches!(
        route,
        Route::Shops { .. }
            | Route::ShopDetail { .. }
            | Route::ShopProducts { .. }
            | Route::ShopPrices { .. }
            | Route::Products { .. }
            | Route::ProductPage { .. }
            | Route::Ads { .. }
            | Route::AdPage { .. }
            | Route::Brands { .. }
            | Route::Rival { .. }
            | Route::Questions { .. }
            | Route::QuestionPlaces { .. }
            | Route::Folders {}
            | Route::AddAd { .. }
            | Route::AddedAd { .. }
            | Route::Board { .. }
            | Route::Niche { .. }
            | Route::Looking { .. }
            | Route::FoundAll { .. }
    )
}

fn is_project_route(route: &Route) -> bool {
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

pub fn is_entry_active(entry: &NavEntry, route: &Route) -> bool {
    match (&entry.route, route) {
        (Route::Ads { .. }, current) => is_discover_route(current),
        (Route::Projects {}, current) => is_project_route(current),
        (Route::Jobs {}, Route::JobDetail { .. })
        | (Route::Dashboard {}, Route::Waiting {})
        | (Route::Results { .. }, Route::OneResult { .. })
        | (
            Route::Create {},
            Route::MakeVersion { .. }
            | Route::LikePost { .. }
            | Route::AnswerPost { .. }
            | Route::StartPost { .. }
            | Route::OwnPost { .. }
            | Route::PostList { .. }
            | Route::PostPage { .. }
            | Route::AgainCheck { .. }
            | Route::VideoPage { .. }
            | Route::VideoFilePage { .. },
        )
        | (
            Route::Publish {},
            Route::Review {}
            | Route::WeekIdeas {}
            | Route::WeekWriting {}
            | Route::Weekly {}
            | Route::AskedPosts {}
            | Route::LateDays {}
            | Route::LateList {}
            | Route::PhonePost { .. }
            | Route::Places { .. }
            | Route::MorePlaces { .. }
            | Route::Planned { .. },
        ) => true,
        (wanted, current) => discriminant(wanted) == discriminant(current),
    }
}
