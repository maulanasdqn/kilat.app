use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::api::early::delete_early_answers;

const PICTURE_SCRIPT: &str = include_str!("picture_file.js");
const BAD_PICTURE: &str = "kilat cannot read this picture. Try a different one.";

#[derive(Deserialize)]
struct SavedPicture {
    image_key: String,
}

pub async fn send_picture_file<T: DeserializeOwned>(
    field_id: &str,
    (method, path): (&str, &str),
) -> Result<T, String> {
    let script = format!(
        "const id = '{field_id}'; const method = '{method}'; \
        const path = '/api/v1{path}'; {PICTURE_SCRIPT}"
    );
    delete_early_answers();
    let answer = document::eval(&script).join::<(String, String)>().await;
    let (text, problem) = answer.map_err(|_| BAD_PICTURE.to_string())?;
    if !problem.is_empty() {
        return Err(problem);
    }
    serde_json::from_str(&text).map_err(|_| BAD_PICTURE.to_string())
}

pub async fn save_picture_file(field_id: &str) -> Result<String, String> {
    let saved = send_picture_file::<SavedPicture>(field_id, ("POST", "/posts/pictures")).await;
    saved.map(|picture| picture.image_key)
}
