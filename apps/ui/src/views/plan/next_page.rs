use crate::api::own_brand_calls::load_own_brands;
use crate::api::session::Session;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::route::Route;

const BRAND_PLAN: &str = "brand-plan";

pub fn save_next_page(for_brand: bool) {
    save_words(BRAND_PLAN, &for_brand);
}

pub async fn take_next_page(session: Session) -> Route {
    let for_brand = load_words::<bool>(BRAND_PLAN).await.unwrap_or(false);
    delete_words(BRAND_PLAN);
    find_next_page(session, for_brand).await
}

pub async fn find_next_page(session: Session, for_brand: bool) -> Route {
    if session.is_brand_waiting() {
        session.refresh().await;
    }
    if for_brand {
        return Route::NewBrand {};
    }
    match load_own_brands().await {
        Ok(page) if page.can_choose => Route::BrandChoice {},
        _ => Route::Credits {},
    }
}
