use chrono::Utc;
use kilat_core::domain::account::SignedIn;
use kilat_core::domain::error::DomainError;
use kilat_core::infrastructure::secret_token::build_token_hash;

use super::AppState;

async fn find_free_brand(
    state: &AppState,
    token: &str,
    signed_in: &SignedIn,
) -> Result<Option<SignedIn>, DomainError> {
    let (brands, waits) = (&state.accounts.brands, &state.accounts.waits);
    let now = Utc::now();
    let from = waits.find_brand_wait(signed_in.tenant.id).await?;
    let Some(from) = from.filter(|from| *from <= now) else {
        return Ok(None);
    };
    let person_id = signed_in.person.id;
    let opened_at = brands.find_open_time(person_id).await?;
    if opened_at.is_some_and(|opened_at| opened_at >= from) {
        return Ok(None);
    }
    let own = brands.list_own_brands(person_id).await?;
    for id in brands.list_account_brands(signed_in.tenant.id).await? {
        let wait = waits.find_brand_wait(id).await?;
        let is_free = wait.is_none_or(|from| from > now);
        if is_free && own.contains(&id) {
            brands.open_own_brand(&build_token_hash(token), id).await?;
            return state.accounts.service.find_session(token).await;
        }
    }
    Ok(None)
}

pub async fn open_free_brand(
    state: &AppState,
    token: Option<&str>,
    signed_in: SignedIn,
) -> Result<(SignedIn, bool), DomainError> {
    let free = match token {
        Some(token) => find_free_brand(state, token, &signed_in).await?,
        None => None,
    };
    let is_new = free.is_some();
    Ok((free.unwrap_or(signed_in), is_new))
}
