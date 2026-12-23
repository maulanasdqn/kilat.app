use super::*;

#[test]
fn product_extra_adds_the_launch_days() {
    assert_eq!(
        build_product_extra("newest", "30"),
        "sort=newest&launched_within_days=30"
    );
    assert_eq!(build_product_extra("sold", "all"), "sort=sold");
}
