use super::*;

#[test]
fn show_line_with_problem() {
    let mut draft = BrandDetails::default();
    let find = |draft: &BrandDetails| find_open_problem(draft).map(|(field, _)| field);
    assert_eq!(find(&draft), Some(BrandField::Name));
    draft.name = "Northbeam".to_string();
    draft.offer = "Coffee".to_string();
    let types = (BrandField::Types, BrandLine::Offer);
    assert_eq!(find_open_problem(&draft), Some(types));
    draft.is_service = true;
    let words = (BrandField::Words, BrandLine::Words);
    assert_eq!(find_open_problem(&draft), Some(words));
    draft.product_types = vec!["Budget app".to_string()];
    assert_eq!(find_open_problem(&draft), None);
}
