#![allow(clippy::empty_enum_variants_with_brackets)]

use dioxus::prelude::*;

use crate::layout::AppLayout;
use crate::views::Ads;
use crate::views::Advertisers;
use crate::views::Brandtracker;
use crate::views::Collect;
use crate::views::Dashboard;
use crate::views::Folders;
use crate::views::JobDetail;
use crate::views::Jobs;
use crate::views::Metrics;
use crate::views::Playground;
use crate::views::Products;
use crate::views::Settings;
use crate::views::ShopDetail;
use crate::views::Shops;
use crate::views::Tenants;

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppLayout)]
        #[redirect("/shops", || Route::Shops {})]
        #[redirect("/shops/:id", |id: String| Route::ShopDetail { id })]
        #[redirect("/products", || Route::Products {})]
        #[redirect("/ads", || Route::Ads {})]
        #[redirect("/advertisers", || Route::Advertisers {})]
        #[route("/")]
        Dashboard {},
        #[nest("/explorer")]
            #[redirect("/", || Route::Shops {})]
            #[route("/shops")]
            Shops {},
            #[route("/shops/:id")]
            ShopDetail { id: String },
            #[route("/products")]
            Products {},
            #[route("/ads")]
            Ads {},
            #[route("/advertisers")]
            Advertisers {},
        #[end_nest]
        #[route("/brandtracker")]
        Brandtracker {},
        #[route("/folders")]
        Folders {},
        #[route("/collect")]
        Collect {},
        #[route("/playground")]
        Playground {},
        #[route("/jobs")]
        Jobs {},
        #[route("/jobs/:id")]
        JobDetail { id: String },
        #[route("/tenants")]
        Tenants {},
        #[route("/metrics")]
        Metrics {},
        #[route("/settings")]
        Settings {},
}
