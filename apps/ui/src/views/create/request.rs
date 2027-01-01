use crate::api::idea_types::ProductAngle;
use crate::api::own_types::BrandSubject;
use crate::api::own_types::OwnProducts;
use crate::api::post_types::PostRequest;
use crate::views::account::attempt::Problem;
use crate::views::create::own_picture::PICTURE_FIELD;

pub fn find_idea_problem(draft: &PostRequest) -> Option<Problem> {
    let idea = draft.idea.as_deref().unwrap_or_default();
    let has_start = draft.ad_id.is_some() || draft.like_id.is_some() || draft.opening.is_some();
    let has_start = has_start || draft.question_id.is_some() || draft.angle.is_some();
    let is_empty = idea.trim().is_empty() && !has_start;
    is_empty.then(|| Problem::build("Write what you want to say", ""))
}

pub fn has_own_product(draft: &PostRequest) -> bool {
    let text = draft.product_text.as_deref().unwrap_or_default();
    draft.image_key.is_some() && !text.trim().is_empty()
}

pub fn find_start_problem(draft: &PostRequest, own: Option<&OwnProducts>) -> Option<Problem> {
    if let Some(problem) = find_idea_problem(draft) {
        return Some(problem);
    }
    let has_product = own.is_none_or(|own| own.is_reading || !own.products.is_empty());
    if has_product || has_own_product(draft) {
        return None;
    }
    let title = if draft.image_key.is_none() {
        "Add a picture for your post"
    } else {
        "Write one sentence about your product"
    };
    Some(Problem::build(title, ""))
}

pub fn find_problem_field(draft: &PostRequest) -> &'static str {
    if find_idea_problem(draft).is_some() {
        "idea"
    } else if draft.image_key.is_none() {
        PICTURE_FIELD
    } else {
        "product-text"
    }
}

fn build_subject_request(draft: &PostRequest, subject: &BrandSubject) -> PostRequest {
    let text = draft.product_text.clone();
    let first = subject.list_pictures(&[]).into_iter().next();
    let first = first.map(|row| row.image_key);
    PostRequest {
        product_text: text.or_else(|| Some(subject.text.clone())),
        image_key: draft.image_key.clone().or(first),
        ..draft.clone()
    }
}

fn find_shown_angle(draft: &PostRequest) -> Option<ProductAngle> {
    let idea = draft.idea.as_deref().unwrap_or_default();
    draft.angle.filter(|_| idea.trim().is_empty())
}

pub fn build_shown_request(draft: &PostRequest, own: Option<&OwnProducts>) -> PostRequest {
    let draft = &PostRequest {
        angle: find_shown_angle(draft),
        ..draft.clone()
    };
    let shown = own.and_then(|own| own.products.first());
    let bare = own.filter(|own| own.is_bare());
    if let Some(own) = bare {
        return build_subject_request(draft, &own.subject);
    }
    PostRequest {
        product_id: draft
            .product_id
            .clone()
            .or_else(|| shown.and_then(|product| product.id.clone())),
        ..draft.clone()
    }
}

#[cfg(test)]
#[path = "request_tests.rs"]
mod tests;
