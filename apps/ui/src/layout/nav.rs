use std::mem::discriminant;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::views::list_query::ListQuery;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Main,
    Team,
}

#[derive(Clone, PartialEq)]
pub struct NavEntry {
    pub route: Route,
    pub label: &'static str,
    pub icon: IconName,
    pub section: NavSection,
}

type NavItem = (Route, &'static str, IconName);

fn build_section(section: NavSection, items: Vec<NavItem>) -> Vec<NavEntry> {
    items
        .into_iter()
        .map(|(route, label, icon)| NavEntry {
            route,
            label,
            icon,
            section,
        })
        .collect()
}

pub fn list_nav_entries() -> Vec<NavEntry> {
    let (list, month) = (ListQuery::default(), String::new());
    let main = vec![
        (Route::Dashboard {}, "Home", IconName::Home),
        (
            Route::Ads { list: list.clone() },
            "Discover",
            IconName::Compass,
        ),
        (Route::Create {}, "Create", IconName::Plus),
        (Route::Publish {}, "Publish", IconName::Calendar),
        (Route::Results { list }, "Results", IconName::BarChart),
    ];
    let team = vec![
        (Route::Customers { month }, "New customers", IconName::Users),
        (Route::Collect {}, "Collect", IconName::Play),
        (Route::Jobs {}, "Jobs", IconName::ListChecks),
        (Route::Playground {}, "Playground", IconName::Flask),
        (Route::Metrics {}, "Metrics", IconName::BarChart),
    ];
    let mut entries = build_section(NavSection::Main, main);
    entries.extend(build_section(NavSection::Team, team));
    entries
}

pub fn list_section(section: NavSection) -> Vec<NavEntry> {
    list_nav_entries()
        .into_iter()
        .filter(|entry| entry.section == section)
        .collect()
}

fn is_writer_route(route: &Route) -> bool {
    matches!(
        route,
        Route::Create {} | Route::Publish {} | Route::Results { .. }
    )
}

pub fn list_main_entries(can_write: bool) -> Vec<NavEntry> {
    let mut entries = list_section(NavSection::Main);
    entries.retain(|entry| can_write || !is_writer_route(&entry.route));
    entries
}

pub fn is_discover_route(route: &Route) -> bool {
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
    )
}

pub fn is_entry_active(entry: &NavEntry, route: &Route) -> bool {
    match (&entry.route, route) {
        (Route::Ads { .. }, current) => is_discover_route(current),
        (Route::Jobs {}, Route::JobDetail { .. })
        | (Route::Dashboard {}, Route::Waiting {})
        | (Route::Results { .. }, Route::OneResult { .. })
        | (
            Route::Create {},
            Route::MakeVersion { .. }
            | Route::LikePost { .. }
            | Route::AnswerPost { .. }
            | Route::StartPost { .. }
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

fn find_settings_label(route: &Route) -> &'static str {
    match route {
        Route::AskedPosts {} => "Say yes to a post",
        Route::WeekIdeas {} => "Ideas for your week",
        Route::WeekWriting {} => "Your week",
        Route::Weekly {} => "Posts each week",
        Route::Reminders { .. } => "Reminders on your phone",
        Route::Devices {} => "Your devices",
        Route::Settings {} => "Settings",
        Route::Help { .. } => "Get help",
        Route::OwnWork {} => "Your work",
        Route::OwnAccount {} | Route::LeaveAccount {} | Route::LeftAccount {} => "Your account",
        Route::ConnectBlog { .. } => "Connect WordPress",
        Route::OwnBrand { .. } | Route::BrandFacts { .. } => "Your brand",
        Route::Team {} => "Your team",
        Route::OwnBrands { .. } | Route::BrandChoice {} => "Your brands",
        Route::OpenBrand { .. } => "One of your brands",
        Route::NewBrand {} => "Add a brand",
        Route::Credits {} => "Plan and credits",
        Route::Plans {} | Route::BrandPlans {} => "Your next plan",
        Route::Paid {} => "Your new plan",
        Route::EmptyCredits { .. } => "More credits",
        Route::LateBillPage {} => "Your payment",
        Route::NewCard {} => "Your new card",
        Route::CancelPlan {} => "Cancel the plan",
        Route::TrialEnd {} => "Your trial ended",
        Route::AddAd { .. } | Route::AddedAd { .. } => "Add an ad",
        _ => "kilat",
    }
}

pub fn find_page_label(route: &Route) -> &'static str {
    match route {
        Route::JobDetail { .. } => "Job detail",
        Route::ShopDetail { .. } => "Shop",
        Route::ShopProducts { .. } | Route::ShopPrices { .. } => "Products of a shop",
        Route::Niche { .. } => "Ads for your niche",
        Route::Shops { .. } => "Shops",
        Route::Products { .. } => "Products",
        Route::ProductPage { .. } => "One product",
        Route::Ads { .. } => "Ads",
        Route::AdPage { .. } => "One ad",
        Route::Looking { .. } => "New ads",
        Route::Brands { .. } => "Brands",
        Route::Rival { .. } => "One competitor",
        Route::Folders {} => "Saved",
        Route::Board { .. } => "One board",
        Route::MakeVersion { .. } => "Your own version",
        Route::LikePost { .. } => "Make another one",
        Route::AnswerPost { .. } => "Answer a question",
        Route::Questions { .. } | Route::QuestionPlaces { .. } => "Questions",
        Route::StartPost { .. } => "Create",
        Route::PostList { .. } => "Your posts",
        Route::PostPage { .. } => "Your post",
        Route::AgainCheck { .. } => "One sentence to check",
        Route::VideoPage { .. } => "Your video",
        Route::VideoFilePage { .. } => "The video file",
        Route::PhonePost { .. } => "Post it yourself",
        Route::Places { .. } => "Where to post",
        Route::Planned { .. } | Route::MorePlaces { .. } => "Your plan",
        Route::OneResult { .. } => "How one post did",
        Route::Review {} => "Plan your posts",
        Route::LateDays {} | Route::LateList {} => "Your late posts",
        Route::Waiting {} => "What needs you",
        Route::Tenants {} => "Tenants",
        other => list_nav_entries()
            .into_iter()
            .find(|entry| discriminant(&entry.route) == discriminant(other))
            .map_or_else(|| find_settings_label(route), |entry| entry.label),
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
