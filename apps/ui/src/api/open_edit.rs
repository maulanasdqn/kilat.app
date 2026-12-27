use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::client::update_json;
use crate::api::client::ApiError;

const BRAND_PATH: &str = "/brand";

static OPEN_EDIT: GlobalSignal<Option<BrandDetails>> = Signal::global(|| None);

pub fn set_open_edit(edit: Option<BrandDetails>) {
    if *OPEN_EDIT.peek() != edit {
        *OPEN_EDIT.write() = edit;
    }
}

pub async fn save_open_edit() -> Result<bool, ApiError> {
    let Some(edit) = OPEN_EDIT.peek().clone() else {
        return Ok(false);
    };
    *OPEN_EDIT.write() = None;
    let saved = update_json::<_, Brand>(BRAND_PATH, &edit).await;
    if saved.is_err() {
        *OPEN_EDIT.write() = Some(edit);
    }
    saved.map(|_| true)
}
