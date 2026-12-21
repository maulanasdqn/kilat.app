#![allow(clippy::empty_enum_variants_with_brackets)]

use dioxus::prelude::*;

use crate::layout::AppLayout;
use crate::views::Carriers;
use crate::views::Dashboard;
use crate::views::JobDetail;
use crate::views::Jobs;
use crate::views::Metrics;
use crate::views::Playground;
use crate::views::Settings;
use crate::views::Tenants;

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppLayout)]
        #[route("/")]
        Dashboard {},
        #[route("/playground")]
        Playground {},
        #[route("/jobs")]
        Jobs {},
        #[route("/jobs/:id")]
        JobDetail { id: String },
        #[route("/tenants")]
        Tenants {},
        #[route("/carriers")]
        Carriers {},
        #[route("/metrics")]
        Metrics {},
        #[route("/settings")]
        Settings {},
}
