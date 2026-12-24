#![allow(clippy::empty_enum_variants_with_brackets)]

use dioxus::prelude::*;

use crate::layout::ShowAppLayout;
use crate::views::ShowAds;
use crate::views::ShowAdvertisers;
use crate::views::ShowBrandtracker;
use crate::views::ShowCollect;
use crate::views::ShowDashboard;
use crate::views::ShowFolders;
use crate::views::ShowJobDetail;
use crate::views::ShowJobs;
use crate::views::ShowMetrics;
use crate::views::ShowPlayground;
use crate::views::ShowProducts;
use crate::views::ShowSettings;
use crate::views::ShowShopDetail;
use crate::views::ShowShops;
use crate::views::ShowTenants;

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(ShowAppLayout)]
        #[redirect("/shops", || Route::Shops {})]
        #[redirect("/shops/:id", |id: String| Route::ShopDetail { id })]
        #[redirect("/products", || Route::Products {})]
        #[redirect("/ads", || Route::Ads {})]
        #[redirect("/advertisers", || Route::Advertisers {})]
        #[route("/", ShowDashboard)]
        Dashboard {},
        #[nest("/explorer")]
            #[redirect("/", || Route::Shops {})]
            #[route("/shops", ShowShops)]
            Shops {},
            #[route("/shops/:id", ShowShopDetail)]
            ShopDetail { id: String },
            #[route("/products", ShowProducts)]
            Products {},
            #[route("/ads", ShowAds)]
            Ads {},
            #[route("/advertisers", ShowAdvertisers)]
            Advertisers {},
        #[end_nest]
        #[route("/brandtracker", ShowBrandtracker)]
        Brandtracker {},
        #[route("/folders", ShowFolders)]
        Folders {},
        #[route("/collect", ShowCollect)]
        Collect {},
        #[route("/playground", ShowPlayground)]
        Playground {},
        #[route("/jobs", ShowJobs)]
        Jobs {},
        #[route("/jobs/:id", ShowJobDetail)]
        JobDetail { id: String },
        #[route("/tenants", ShowTenants)]
        Tenants {},
        #[route("/metrics", ShowMetrics)]
        Metrics {},
        #[route("/settings", ShowSettings)]
        Settings {},
}
