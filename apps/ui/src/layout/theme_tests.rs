use super::*;

#[test]
fn use_phone_first() {
    assert_eq!(get_class(None), "");
    assert_eq!(read_choice("blue"), None);
}

#[test]
fn read_saved_choice() {
    assert_eq!(get_class(read_choice("light")), "light");
    assert_eq!(get_class(read_choice("dark")), "dark");
}
