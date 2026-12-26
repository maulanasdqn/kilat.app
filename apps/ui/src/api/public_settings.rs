use dioxus::prelude::*;
use serde::Deserialize;
use serde::Serialize;

use crate::api::public_plans::read_public_plans;
use crate::api::public_plans::PublicPlans;

const DEFAULT_SITE_URL: &str = "https://kilat.app";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicSettings {
    pub is_writer_open: bool,
    pub is_sign_up_open: bool,
    pub is_launch_open: bool,
    pub site_url: String,
    pub support_email: Option<String>,
    pub plans: Option<PublicPlans>,
}

pub fn install_public_settings() {
    let settings = use_server_cached(read_settings);
    use_context_provider(|| settings);
}

pub fn use_public_settings() -> PublicSettings {
    use_context()
}

fn read_settings() -> PublicSettings {
    let read = |name: &str| std::env::var(name).ok();
    let is_open = |name: &str| read(name).as_deref() == Some("true");
    PublicSettings {
        is_writer_open: is_open("POST_WRITER_OPEN"),
        is_sign_up_open: is_open("SIGN_UP_OPEN"),
        is_launch_open: is_open("LAUNCH_LIST_OPEN"),
        site_url: read("SITE_URL").unwrap_or_else(|| DEFAULT_SITE_URL.to_string()),
        support_email: read("SUPPORT_EMAIL").filter(|email| !email.is_empty()),
        plans: read_public_plans(read),
    }
}
