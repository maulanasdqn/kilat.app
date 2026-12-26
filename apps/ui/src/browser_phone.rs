use std::future::Future;

use dioxus::prelude::*;
use serde::Deserialize;

use crate::api::phone_calls::Phone;

const PHONE_SCRIPT: &str = include_str!("phone.js");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhoneState {
    #[default]
    Closed,
    Install,
    Ask,
    Blocked,
    On,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct PhoneLook {
    pub state: PhoneState,
    pub address: Option<String>,
    pub is_home: bool,
    pub is_hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PhoneStart {
    pub state: PhoneState,
    pub phone: Option<Phone>,
}

pub async fn load_phone_look() -> PhoneLook {
    let script = format!("{PHONE_SCRIPT} return await findLook();");
    let answer = document::eval(&script).join::<PhoneLook>().await;
    answer.unwrap_or_default()
}

pub fn start_phone(public_key: &str) -> impl Future<Output = Option<PhoneStart>> {
    let key = serde_json::Value::from(public_key);
    let running = document::eval(&format!(
        "{PHONE_SCRIPT} try {{ return await start({key}); }} catch {{ return null; }}"
    ));
    async move { running.join::<Option<PhoneStart>>().await.ok().flatten() }
}

pub async fn stop_phone() {
    let script = format!("{PHONE_SCRIPT} try {{ await stop(); }} catch {{}} return 0;");
    let _ = document::eval(&script).join::<u32>().await;
}

pub fn hide_phone_card() {
    let _ = document::eval(&format!("{PHONE_SCRIPT} hide();"));
}
