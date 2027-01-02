use super::*;
use crate::domain::post::PostWords;
use crate::domain::post_plan::{PostPlace, PostPlan};
use crate::domain::post_waiting::PostTask;
use crate::domain::product_stock::ProductStock;

fn build_planned(hours: i64) -> Post {
    let now = Utc::now();
    Post {
        product: PostProduct {
            title: "House Blend".to_string(),
            price: Some(1_400),
            currency: "USD".to_string(),
            link: Some("https://glow.com/products/house".to_string()),
            ..PostProduct::default()
        },
        words: PostWords {
            first_line: "Fresh beans.".to_string(),
            text: "Roasted on Monday for $14.".to_string(),
            ..PostWords::default()
        },
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram],
            goes_out_at: now + Duration::hours(hours),
            planned_by: Some(Uuid::nil()),
            ..PostPlan::default()
        }),
        ..Post::build_test()
    }
}

fn build_read(price: i64, is_sold_out: bool) -> ProductRead {
    ProductRead::Found {
        price,
        choices: String::new(),
        description: String::new(),
        photos: Vec::new(),
        stock: ProductStock {
            is_sold_out,
            ..ProductStock::default()
        },
    }
}

fn select_choice(post: Post, choice: StockChoice) -> Post {
    let chosen = post.build_stock_choice((choice, None), Utc::now());
    chosen.expect("The choice is closed.")
}

#[test]
fn stop_sold_out_post() {
    let now = Utc::now();
    let post = build_shop_post(build_planned(1), &build_read(400, true), now);
    assert!(post.is_stock_stopped() && post.claims.is_empty());
    assert_eq!(post.product.price, Some(1_400));
    assert_eq!(post.find_task(now), Some(PostTask::SoldOut));
    assert!(post.is_stock_old(now));
    let unread = build_shop_post(post.clone(), &ProductRead::Unread, now);
    assert!(unread.is_stock_stopped());
    let back = build_shop_post(post, &build_read(1_400, false), now);
    assert!(back.stock_stop.is_none() && back.plan.is_some());
    assert!(!back.is_stock_old(now));
}

#[test]
fn wait_for_product() {
    let now = Utc::now();
    let post = build_shop_post(build_planned(1), &build_read(1_400, true), now);
    let post = select_choice(post, StockChoice::Wait);
    assert!(post.is_stock_waiting() && post.plan.is_none());
    assert_eq!(post.find_task(now), None);
    let post = build_shop_post(post, &build_read(1_400, true), now);
    assert!(post.is_stock_waiting());
    let post = build_shop_post(post, &build_read(1_700, false), now);
    assert_eq!(post.find_task(now), Some(PostTask::Back));
    assert_eq!(post.claims.len(), 1);
    assert_eq!(
        post.stock_stop.and_then(|stop| stop.person_id),
        Some(Uuid::nil())
    );
}

#[test]
fn send_post_anyway() {
    let now = Utc::now();
    let post = build_shop_post(build_planned(1), &build_read(1_400, true), now);
    let post = select_choice(post, StockChoice::Anyway);
    assert!(!post.is_stopped() && post.plan.is_some());
    assert!(!post.is_stock_old(now + Duration::days(2)));
    let post = build_shop_post(post, &build_read(1_400, true), now);
    assert!(!post.is_stopped());
    let plan = build_planned(30).plan.expect("There is no plan.");
    let post = build_shop_post(post.build_planned(plan), &build_read(1_400, true), now);
    assert!(!post.is_stopped());
    let again = post.build_stock_choice((StockChoice::Wait, None), now);
    assert!(again.is_err());
}

#[test]
fn open_stop_again() {
    let now = Utc::now();
    let post = build_shop_post(build_planned(1), &build_read(1_400, true), now);
    let same = post.plan.clone().expect("There is no plan.");
    assert!(post.clone().build_planned(same).is_stock_stopped());
    let plan = build_planned(30).plan.expect("There is no plan.");
    let moved = post.build_planned(plan);
    assert!(!moved.is_stopped() && moved.is_stock_old(now));
}

#[test]
fn remove_late_plan() {
    let now = Utc::now();
    let post = build_shop_post(build_planned(-3), &build_read(1_400, true), now);
    let post = build_shop_post(post, &build_read(1_400, false), now);
    assert!(post.is_stock_back() && post.plan.is_none());
}
