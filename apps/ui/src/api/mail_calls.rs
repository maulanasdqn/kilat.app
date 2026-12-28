use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::update_json;
use crate::api::client::ApiError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MailKind {
    Due,
    Daily,
    Trial,
    Weekly,
    Work,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MailChoices {
    pub has_mail: bool,
    pub is_confirmed: bool,
    pub stopped: Vec<MailKind>,
}

pub async fn load_mail_choices() -> Result<MailChoices, ApiError> {
    fetch_json("/account/mails").await
}

pub async fn save_mail_choice(kind: MailKind, is_on: bool) -> Result<MailChoices, ApiError> {
    let body = json!({ "kind": kind, "is_on": is_on });
    update_json("/account/mails", &body).await
}

pub const YES_KIND: &str = "yes";

pub async fn send_link_choice((kind, code): (&str, &str), is_on: bool) -> Result<(), ApiError> {
    let action = if is_on { "start" } else { "stop" };
    let path = if kind == YES_KIND {
        format!("/yes/{action}?code={code}")
    } else {
        format!("/mails/{action}?kind={kind}&key={code}")
    };
    send_quiet(&path, &json!({})).await
}
