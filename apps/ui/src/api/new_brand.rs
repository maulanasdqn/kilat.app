use dioxus::core::spawn_forever;

use crate::api::account_types::Person;
use crate::browser::load_page_again;

pub fn open_new_brand(person: &Person) -> bool {
    if person.has_new_brand {
        spawn_forever(load_page_again());
    }
    person.has_new_brand
}
