use dioxus::prelude::*;

use crate::api::session::use_session;

pub type TeamKey = Option<(Option<String>, bool)>;

pub fn use_team_key() -> Memo<TeamKey> {
    let session = use_session();
    use_memo(move || {
        let person = session.person()?;
        Some((person.brand.extra_brand_id, person.features.is_owner))
    })
}
