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
    let list = ListQuery::default();
    let main = vec![
        (Route::Dashboard {}, "Home", IconName::Home),
        (Route::Ads { list }, "Discover", IconName::Compass),
        (Route::Create {}, "Create", IconName::Plus),
    ];
    let team = vec![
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

pub fn list_main_entries(can_write: bool) -> Vec<NavEntry> {
    let mut entries = list_section(NavSection::Main);
    entries.retain(|entry| can_write || entry.route != Route::Create {});
    entries
}

pub fn is_discover_route(route: &Route) -> bool {
    matches!(
        route,
        Route::Shops { .. }
            | Route::ShopDetail { .. }
            | Route::ShopProducts { .. }
            | Route::Products { .. }
            | Route::ProductPage { .. }
            | Route::Ads { .. }
            | Route::AdPage { .. }
            | Route::Brands { .. }
            | Route::Folders {}
            | Route::Board { .. }
            | Route::Niche { .. }
            | Route::Looking { .. }
    )
}

pub fn is_entry_active(entry: &NavEntry, route: &Route) -> bool {
    match (&entry.route, route) {
        (Route::Ads { .. }, current) => is_discover_route(current),
        (Route::Jobs {}, Route::JobDetail { .. })
        | (Route::Create {}, Route::MakeVersion { .. } | Route::PostPage { .. }) => true,
        (wanted, current) => discriminant(wanted) == discriminant(current),
    }
}

pub fn find_page_label(route: &Route) -> &'static str {
    match route {
        Route::JobDetail { .. } => "Job detail",
        Route::ShopDetail { .. } => "Shop",
        Route::ShopProducts { .. } => "Products of a shop",
        Route::Niche { .. } => "Ads for your niche",
        Route::Shops { .. } => "Shops",
        Route::Products { .. } => "Products",
        Route::ProductPage { .. } => "One product",
        Route::Ads { .. } => "Ads",
        Route::AdPage { .. } => "One ad",
        Route::Looking { .. } => "New ads",
        Route::Brands { .. } => "Brands",
        Route::Folders {} => "Saved",
        Route::Board { .. } => "One board",
        Route::MakeVersion { .. } => "Your own version",
        Route::PostPage { .. } => "Your post",
        Route::Settings {} => "Settings",
        Route::Tenants {} => "Tenants",
        other => list_nav_entries()
            .into_iter()
            .find(|entry| discriminant(&entry.route) == discriminant(other))
            .map_or("kilat", |entry| entry.label),
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
