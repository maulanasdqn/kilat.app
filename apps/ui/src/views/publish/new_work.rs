use dioxus::prelude::*;

use crate::api::blog_calls::BlogSite;
use crate::api::post_types::Post;
use crate::route::Route;
use crate::views::publish::more_words::find_copy_label;
use crate::views::publish::more_words::format_article_row;
use crate::views::publish::more_words::format_row;
use crate::views::publish::more_words::MoreChoice;
use crate::views::publish::more_words::WorkRows;
use crate::views::publish::more_words::CARDS;
use crate::views::publish::more_words::NEW_TITLE;
use crate::views::publish::places::ShowChoiceRow;
use crate::views::publish::post_loader::SECOND;

#[component]
pub fn ShowNewWork(
    copies: Vec<Post>,
    rows: WorkRows,
    site: BlogSite,
    mut chosen: Signal<MoreChoice>,
) -> Element {
    let cards = format_row(CARDS, rows.find_price(rows.carousel.price));
    let page = format_article_row(&site, rows.find_price(rows.article.price));
    let set_carousel = move |()| {
        let has = chosen.peek().has_carousel;
        chosen.write().has_carousel = !has;
    };
    let set_article = move |()| {
        let has = chosen.peek().has_article;
        chosen.write().has_article = !has;
    };
    rsx! {
        if rows.has_open() {
            h2 { class: "mt-3 text-base font-semibold leading-6 text-foreground", "{NEW_TITLE}" }
        }
        if rows.carousel.is_open {
            ShowChoiceRow { name: "Carousel", detail: cards, is_chosen: chosen.read().has_carousel, on_choice: set_carousel }
        }
        if rows.article.is_open {
            ShowChoiceRow { name: "Article", detail: page, is_chosen: chosen.read().has_article, on_choice: set_article }
        }
        for copy in copies {
            Link { key: "{copy.id}", to: Route::PostPage { id: copy.id.clone() }, class: SECOND, "{find_copy_label(&copy)}" }
        }
    }
}
