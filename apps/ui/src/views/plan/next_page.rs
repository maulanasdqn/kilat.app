use serde::Deserialize;
use serde::Serialize;

use crate::api::own_brand_calls::load_own_brands;
use crate::api::session::Session;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::route::Route;

const PLAN_WORK: &str = "plan-work";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaidWork {
    #[default]
    Plan,
    Brand,
    Ideas,
    Weekly,
    Writing,
    Post(String),
}

impl PaidWork {
    pub fn build(for_brand: bool) -> Self {
        if for_brand {
            Self::Brand
        } else {
            Self::Plan
        }
    }

    pub fn find_page(&self) -> Route {
        match self {
            Self::Plan => Route::Credits {},
            Self::Brand => Route::NewBrand {},
            Self::Ideas => Route::WeekIdeas {},
            Self::Weekly => Route::Weekly {},
            Self::Writing => Route::WeekWriting {},
            Self::Post(id) => Route::PostPage { id: id.clone() },
        }
    }
}

pub fn save_next_page(work: &PaidWork) {
    save_words(PLAN_WORK, work);
}

pub async fn take_next_page(session: Session) -> Route {
    let work = load_words::<PaidWork>(PLAN_WORK).await.unwrap_or_default();
    delete_words(PLAN_WORK);
    find_next_page(session, &work).await
}

pub async fn find_next_page(session: Session, work: &PaidWork) -> Route {
    if session.is_brand_waiting() {
        session.refresh().await;
    }
    if *work == PaidWork::Brand {
        return work.find_page();
    }
    match load_own_brands().await {
        Ok(page) if page.can_choose => Route::BrandChoice {},
        _ => work.find_page(),
    }
}
