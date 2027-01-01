use super::*;

const KEY: &str = "/explorer/products?q=beans";

fn build_place(page: i64) -> ListPlace {
    ListPlace {
        view: "all".to_string(),
        search: "beans".to_string(),
        page,
    }
}

#[test]
fn save_place_and_rows() {
    let mut memory = ListMemory::default();
    memory.save_place(KEY, build_place(1), 0.0);
    memory.save_rows(KEY, vec![1, 2]);
    memory.save_place(KEY, build_place(3), 1.0);
    assert_eq!(memory.find_place(KEY, 2.0), Some(build_place(3)));
    assert_eq!(memory.find_rows::<Vec<i32>>(KEY), Some(vec![1, 2]));
    assert_eq!(memory.find_rows::<Vec<String>>(KEY), None);
    assert_eq!(memory.find_place("/explorer/products", 2.0), None);
}

#[test]
fn hide_old_place() {
    let mut memory = ListMemory::default();
    memory.save_place(KEY, build_place(3), 0.0);
    assert!(memory.find_place(KEY, MAX_MILLIS).is_some());
    assert!(memory.find_place(KEY, MAX_MILLIS + 1.0).is_none());
}

#[test]
fn hold_few_lists() {
    let mut memory = ListMemory::default();
    for place in 0..=MAX_LISTS {
        memory.save_place(&place.to_string(), build_place(1), 0.0);
    }
    assert!(memory.find_place("0", 0.0).is_none());
    assert!(memory.find_place("1", 0.0).is_some());
}
