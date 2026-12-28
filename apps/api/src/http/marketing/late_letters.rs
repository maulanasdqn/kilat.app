use chrono::{DateTime, Utc};
use kilat_core::domain::account::Person;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_late::{is_quiet_week, list_late_posts, list_new_moments};
use kilat_core::domain::post_plan::parse_zone;
use uuid::Uuid;

use super::post_letters::build_letter;
use crate::http::AppState;

async fn load_planned(
    state: &AppState,
    workspace_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<Post>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let rows = posts.list_planned(workspace_id).await?;
    Ok(rows.into_iter().map(|row| row.build_current(now)).collect())
}

async fn send_brand_mail(
    state: &AppState,
    (person, workspace_id, brand): (&Person, Uuid, &BrandProfile),
    (posts, now): (&[Post], DateTime<Utc>),
) -> Result<bool, DomainError> {
    let zone = brand.time_zone.as_deref().map(parse_zone);
    let Some(Ok(zone)) = zone else {
        return Ok(false);
    };
    let found = list_new_moments(posts, (zone, now));
    let letter = build_letter(state, (person, brand.clone()), MailKind::Daily).await?;
    let Some(mail) = letter.build_still_mail(workspace_id, &found, now) else {
        return Ok(false);
    };
    state.accounts.service.send_mail(&mail).await?;
    Ok(true)
}

pub(super) async fn send_still_mail(
    state: &AppState,
    (person, brands): (&Person, &[(Uuid, BrandProfile)]),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    if state.marketing.posts.service.is_none() {
        return Ok(());
    }
    let mails = &person.mails;
    let is_known = |post: &Post| mails.late_posts.contains(&post.build_late_key());
    for (workspace_id, brand) in brands {
        let posts = load_planned(state, *workspace_id, now).await?;
        let late = list_late_posts(&posts, now);
        if late.iter().all(is_known) || !is_quiet_week(&late, (mails.mailed_at, now)) {
            continue;
        }
        let owned = (person, *workspace_id, brand);
        if !send_brand_mail(state, owned, (&posts, now)).await? {
            continue;
        }
        let keys = mails.late_posts.iter().cloned();
        let keys = keys.chain(late.iter().map(Post::build_late_key));
        let keys: Vec<String> = keys.collect();
        let mails = &state.accounts.mails;
        return mails.save_late_posts(person.id, &keys).await;
    }
    Ok(())
}
