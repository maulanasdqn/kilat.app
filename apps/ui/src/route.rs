#![allow(clippy::empty_enum_variants_with_brackets)]

use dioxus::prelude::*;

use crate::layout::AppLayout;
use crate::layout::RootLayout;
use crate::layout::TeamLayout;
use crate::views::Ads;
use crate::views::Advertisers;
use crate::views::Brandtracker;
use crate::views::Collect;
use crate::views::ConfirmEmail;
use crate::views::Dashboard;
use crate::views::Folders;
use crate::views::JobDetail;
use crate::views::Jobs;
use crate::views::LogIn;
use crate::views::Metrics;
use crate::views::NewPassword;
use crate::views::Niche;
use crate::views::Playground;
use crate::views::Products;
use crate::views::ResetPassword;
use crate::views::Settings;
use crate::views::ShopDetail;
use crate::views::Shops;
use crate::views::SignUp;
use crate::views::Tenants;
use crate::views::Welcome;

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(RootLayout)]
        #[route("/sign-up")]
        SignUp {},
        #[route("/log-in")]
        LogIn {},
        #[route("/reset-password")]
        ResetPassword {},
        #[route("/new-password?:token")]
        NewPassword { token: String },
        #[route("/confirm-email?:token")]
        ConfirmEmail { token: String },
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
                #[route("/niche/:name")]
                Niche { name: String },
            #[end_nest]
            #[route("/brandtracker")]
            Brandtracker {},
            #[route("/folders")]
            Folders {},
            #[route("/settings")]
            Settings {},
            #[layout(TeamLayout)]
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
            #[end_layout]
        #[end_layout]
        #[route("/welcome")]
        Welcome {},
}
