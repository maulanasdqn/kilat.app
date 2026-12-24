use super::*;

#[test]
fn build_domain_drops_www() {
    assert_eq!(
        build_domain_extra("www.glow.com"),
        "domain=glow.com&sort=running"
    );
}
