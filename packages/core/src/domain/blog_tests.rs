use super::*;

#[test]
fn parse_typed_addresses() {
    for (typed, wanted) in [
        ("northbeam.example", "northbeam.example"),
        (" https://Northbeam.example/ ", "northbeam.example"),
        ("http://northbeam.example/blog/", "northbeam.example/blog"),
        ("northbeam.example/wp-admin/index.php", "northbeam.example"),
        ("northbeam.example/?utm=1", "northbeam.example"),
    ] {
        assert_eq!(parse_address(typed).ok().as_deref(), Some(wanted));
    }
}

#[test]
fn reject_odd_addresses() {
    for typed in ["", "  ", "https://", "me@northbeam.example", "north beam"] {
        assert!(parse_address(typed).is_err(), "{typed}");
    }
}
