use crate::api::result_types::PostOpening;
use crate::views::week::idea_words::format_gain;

pub fn format_carousel_idea(product: Option<&str>) -> String {
    format!("Make a carousel about {}", product.unwrap_or("your brand"))
}

pub fn format_lesson_idea(opening: PostOpening, product: Option<&str>) -> String {
    let subject = product.unwrap_or("your brand");
    match opening {
        PostOpening::Question => format!("Ask a question about {subject}"),
        PostOpening::Number => format!("Start with a number about {subject}"),
        PostOpening::Plain => format!("Say one simple thing about {subject}"),
    }
}

pub fn format_lesson_reason((opening, is_carousel): (PostOpening, bool), percent: i64) -> String {
    let gain = format_gain(percent);
    match opening {
        _ if is_carousel => format!("Carousels get {gain}"),
        PostOpening::Question => format!("Questions get {gain}"),
        PostOpening::Number => format!("Posts with a number get {gain}"),
        PostOpening::Plain => format!("A simple first line gets {gain}"),
    }
}
