use super::*;
use crate::api::post_types::PostProduct;

fn build_choices(count: i64, shop_count: i64) -> ProductChoices {
    ProductChoices {
        total: 3,
        count,
        shop_count,
        ..ProductChoices::default()
    }
}

#[test]
fn format_count_of_products() {
    let choices = build_choices(250, 250);
    assert_eq!(format_choice_count(&choices, " "), "250 products");
    let found = format_choice_count(&choices, "kettle");
    assert_eq!(found, "3 of your 250 products");
    let part = format_choice_count(&build_choices(1_000, 3_200), "");
    assert_eq!(part, "kilat has 1,000 of your 3,200 products");
    assert_eq!(format_choice_count(&build_choices(1, 1), ""), "1 product");
}

#[test]
fn show_search_for_many() {
    assert!(!has_search(&build_choices(8, 8)));
    assert!(has_search(&build_choices(9, 9)));
    assert!(has_search(&build_choices(8, 300)));
}

#[test]
fn join_pages_of_products() {
    let build_page = |ids: &[&str]| ProductChoices {
        products: ids
            .iter()
            .map(|id| PostProduct {
                id: Some(id.to_string()),
                ..PostProduct::default()
            })
            .collect(),
        ..build_choices(3, 3)
    };
    let first = build_page(&["a", "b"]);
    assert!(first.has_more());
    let all = first.join_page(build_page(&["b", "c"]));
    assert_eq!((all.products.len(), all.has_more()), (3, false));
}

#[test]
fn format_line_of_product() {
    let mut product = PostProduct {
        price: Some(2_100),
        currency: "USD".to_string(),
        ..PostProduct::default()
    };
    let format = |product: &PostProduct| product.format_line(" on your shop");
    assert_eq!(format(&product).as_deref(), Some("$21.00 on your shop"));
    product.has_more_prices = true;
    let line = format(&product);
    assert_eq!(line.as_deref(), Some("From $21.00 on your shop"));
    product.is_sold_out = true;
    assert_eq!(format(&product).as_deref(), Some("Sold out"));
    assert_eq!(PostProduct::default().format_line(""), None);
}
