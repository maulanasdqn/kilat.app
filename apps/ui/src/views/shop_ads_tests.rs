use super::*;

#[test]
fn domain_filter_drops_www() {
    assert_eq!(
        build_domain_extra("www.glow.com"),
        "domain=glow.com&sort=running"
    );
}
