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

fn build_entry(route: Route, label: &'static str, icon: IconName, section: NavSection) -> NavEntry {
    NavEntry {
        route,
        label,
        icon,
        section,
    }
}

pub fn list_nav_entries() -> Vec<NavEntry> {
    use NavSection::{Main, Team};
    vec![
        build_entry(Route::Dashboard {}, "Home", IconName::Home, Main),
        build_entry(
            Route::Ads {
                list: ListQuery::default(),
            },
            "Discover",
            IconName::Compass,
            Main,
        ),
        build_entry(Route::Collect {}, "Collect", IconName::Play, Team),
        build_entry(Route::Jobs {}, "Jobs", IconName::ListChecks, Team),
        build_entry(Route::Playground {}, "Playground", IconName::Flask, Team),
        build_entry(Route::Metrics {}, "Metrics", IconName::BarChart, Team),
    ]
}

pub fn list_section(section: NavSection) -> Vec<NavEntry> {
    list_nav_entries()
        .into_iter()
        .filter(|entry| entry.section == section)
        .collect()
}

pub fn is_discover_route(route: &Route) -> bool {
    matches!(
        route,
        Route::Shops { .. }
            | Route::ShopDetail { .. }
            | Route::Products { .. }
            | Route::ProductPage { .. }
            | Route::Ads { .. }
            | Route::AdPage { .. }
            | Route::Brandtracker { .. }
            | Route::Folders {}
            | Route::Advertisers { .. }
            | Route::Niche { .. }
    )
}

pub fn is_entry_active(entry: &NavEntry, route: &Route) -> bool {
    match (&entry.route, route) {
        (Route::Ads { .. }, current) => is_discover_route(current),
        (Route::Jobs {}, Route::JobDetail { .. }) => true,
        (wanted, current) => discriminant(wanted) == discriminant(current),
    }
}

pub fn find_page_label(route: &Route) -> &'static str {
    match route {
        Route::JobDetail { .. } => "Job detail",
        Route::ShopDetail { .. } => "Shop detail",
        Route::Niche { .. } => "Ads for your niche",
        Route::Shops { .. } => "Shops",
        Route::Products { .. } => "Products",
        Route::ProductPage { .. } => "One product",
        Route::Ads { .. } => "Ads",
        Route::AdPage { .. } => "One ad",
        Route::Brandtracker { .. } => "Competitors",
        Route::Folders {} => "Saved",
        Route::Settings {} => "Settings",
        Route::Tenants {} => "Tenants",
        Route::Advertisers { .. } => "Advertisers",
        other => list_nav_entries()
            .into_iter()
            .find(|entry| discriminant(&entry.route) == discriminant(other))
            .map_or("kilat", |entry| entry.label),
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
