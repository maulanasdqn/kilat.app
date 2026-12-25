mod brand_link;
mod brand_list;
mod brand_mark;
mod brand_offer;
mod brand_words;
mod new_brand;
mod remove_brand;
mod removed_card;
mod wanted_brand;

use crate::route::Route;

pub const OWN_BRANDS: Route = Route::OwnBrands {
    remove: String::new(),
};

pub use brand_link::ShowBrandAction;
pub use brand_link::ShowBrandLine;
pub use brand_link::ShowBrandLink;
pub use brand_list::ShowOwnBrands;
pub use brand_mark::ShowBrandMark;
pub use brand_offer::ShowBrandOffer;
pub use new_brand::ShowNewBrand;
pub use wanted_brand::save_new_brand;
pub use wanted_brand::start_brand;
pub use wanted_brand::NewBrand;
