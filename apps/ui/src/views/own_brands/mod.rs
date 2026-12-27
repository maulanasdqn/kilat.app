mod brand_choice;
mod brand_lines;
mod brand_link;
mod brand_list;
pub mod brand_mark;
mod brand_offer;
pub mod brand_page;
mod brand_page_words;
pub mod brand_words;
mod choice_words;
mod fact_form;
mod fact_proof;
mod fact_rows;
mod fact_words;
mod facts_link;
mod facts_page;
mod language_box;
mod language_note;
mod left_out;
mod new_brand;
mod open_brand;
mod remove_brand;
mod removed_card;
mod wait_note;
mod wanted_brand;

use crate::route::Route;

pub const OWN_BRANDS: Route = Route::OwnBrands {
    remove: String::new(),
};

pub use brand_choice::ShowBrandChoice;
pub use brand_link::ShowBrandAction;
pub use brand_link::ShowBrandLine;
pub use brand_link::ShowBrandLink;
pub use brand_list::ShowOwnBrands;
pub use brand_mark::ShowBrandMark;
pub use brand_offer::ShowBrandOffer;
pub use brand_words::format_brand_name;
pub use fact_rows::ShowFoundFacts;
pub use fact_rows::ShowWayChoice;
pub use facts_link::ShowFactOffer;
pub use facts_page::ShowFacts;
pub use new_brand::ShowNewBrand;
pub use open_brand::ShowOpenBrand;
pub use wait_note::ShowWaitNote;
pub use wanted_brand::save_new_brand;
pub use wanted_brand::start_brand;
pub use wanted_brand::NewBrand;
