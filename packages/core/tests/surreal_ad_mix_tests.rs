mod ad_shelf;

use ad_shelf::{build_ad, build_running, connect_shelf, LIST};
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::list_page::ListFilter;

fn build_page_filter(page: i64) -> AdFilter {
    AdFilter {
        list: ListFilter {
            page,
            per_page: 3,
            ..LIST
        },
        ..build_running()
    }
}

#[tokio::test]
async fn sort_brands_on_pages() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    let drafts = [
        ("cove", 1),
        ("bay", 2),
        ("mill", 3),
        ("mill", 4),
        ("mill", 5),
        ("mill", 6),
    ];
    for (brand, handle) in drafts {
        shelf
            .save(&build_ad(brand, handle, &format!("{brand} {handle}")))
            .await;
    }
    let mut bodies = Vec::new();
    for page in [1, 2] {
        let found = shelf.list(build_page_filter(page)).await;
        assert_eq!(found.total, 6);
        bodies.extend(found.items.into_iter().filter_map(|ad| ad.details.body));
    }
    let expected = ["mill 6", "mill 5", "bay 2", "cove 1", "mill 4", "mill 3"];
    assert_eq!(bodies, expected);
}
