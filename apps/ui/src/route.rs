#![allow(clippy::empty_enum_variants_with_brackets)]

use dioxus::prelude::*;

use crate::layout::AppLayout;
use crate::layout::RootLayout;
use crate::layout::TeamLayout;
use crate::views::list_query::ListQuery;
use crate::views::AdPage;
use crate::views::Ads;
use crate::views::Brands;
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
use crate::views::NotFound;
use crate::views::Playground;
use crate::views::ProductPage;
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
            #[redirect("/shops", || Route::Shops { list: ListQuery::default() })]
            #[redirect("/shops/:id", |id: String| Route::ShopDetail { id })]
            #[redirect("/products", || Route::Products { list: ListQuery::default() })]
            #[redirect("/products/:id", |id: String| Route::ProductPage { id })]
            #[redirect("/ads", || Route::Ads { list: ListQuery::default() })]
            #[redirect("/ads/:id", |id: String| Route::AdPage { id })]
            #[redirect("/advertisers", || Route::Brands { list: ListQuery::default() })]
            #[redirect("/brandtracker", || Route::Brands { list: ListQuery::default() })]
            #[redirect("/folders", || Route::Folders {})]
            #[route("/")]
            Dashboard {},
            #[nest("/explorer")]
                #[redirect("/", || Route::Ads { list: ListQuery::default() })]
                #[route("/shops?:..list")]
                Shops { list: ListQuery },
                #[route("/shops/:id")]
                ShopDetail { id: String },
                #[route("/products?:..list")]
                Products { list: ListQuery },
                #[route("/products/:id")]
                ProductPage { id: String },
                #[route("/ads?:..list")]
                Ads { list: ListQuery },
                #[route("/ads/:id")]
                AdPage { id: String },
                #[redirect("/advertisers", || Route::Brands { list: ListQuery::default() })]
                #[redirect("/competitors", || Route::Brands { list: ListQuery::default() })]
                #[route("/brands?:..list")]
                Brands { list: ListQuery },
                #[route("/saved")]
                Folders {},
                #[route("/niche/:name")]
                Niche { name: String },
            #[end_nest]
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
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}
