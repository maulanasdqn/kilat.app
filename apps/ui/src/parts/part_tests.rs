use crate::parts::Part;

#[test]
fn find_each_part() {
    for part in Part::ALL {
        assert_eq!(Part::find(part.get_name()), Some(part));
    }
    assert_eq!(Part::find(""), None);
}
