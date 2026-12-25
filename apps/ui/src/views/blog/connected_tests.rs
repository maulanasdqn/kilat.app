use super::*;

#[test]
fn read_values_with_spaces() {
    assert_eq!(read_address_value("sam+hill"), "sam hill");
    assert_eq!(read_address_value("sam hill"), "sam hill");
}
