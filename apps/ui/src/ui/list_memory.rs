use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use crate::api::connection::get_now;

const MAX_LISTS: usize = 8;
const MAX_MILLIS: f64 = 1_800_000.0;

thread_local! {
    static MEMORY: RefCell<ListMemory> = const { RefCell::new(ListMemory { lists: Vec::new() }) };
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListPlace {
    pub view: String,
    pub search: String,
    pub page: i64,
}

#[derive(Clone)]
struct SavedList {
    key: String,
    place: ListPlace,
    rows: Option<Rc<dyn Any>>,
    saved_at: f64,
}

#[derive(Default)]
pub struct ListMemory {
    lists: Vec<SavedList>,
}

impl ListMemory {
    fn take_list(&mut self, key: &str) -> Option<SavedList> {
        let place = self.lists.iter().position(|list| list.key == key)?;
        Some(self.lists.remove(place))
    }

    fn add_list(&mut self, list: SavedList) {
        self.lists.push(list);
        if self.lists.len() > MAX_LISTS {
            self.lists.remove(0);
        }
    }

    pub fn save_place(&mut self, key: &str, place: ListPlace, now: f64) {
        let old = self.take_list(key);
        self.add_list(SavedList {
            key: key.to_string(),
            place,
            rows: old.and_then(|list| list.rows),
            saved_at: now,
        });
    }

    pub fn save_rows<T: 'static>(&mut self, key: &str, rows: T) {
        if let Some(mut list) = self.take_list(key) {
            list.rows = Some(Rc::new(rows));
            self.add_list(list);
        }
    }

    pub fn find_place(&self, key: &str, now: f64) -> Option<ListPlace> {
        let mut lists = self.lists.iter();
        let list = lists.find(|list| list.key == key)?;
        (now - list.saved_at <= MAX_MILLIS).then(|| list.place.clone())
    }

    pub fn find_rows<T: Clone + 'static>(&self, key: &str) -> Option<T> {
        let mut lists = self.lists.iter();
        let list = lists.find(|list| list.key == key)?;
        list.rows.as_ref()?.downcast_ref::<T>().cloned()
    }
}

#[cfg(target_arch = "wasm32")]
fn is_back_visit() -> bool {
    let answer = js_sys::eval("window.kilatIsBack?.() === true");
    answer.ok().and_then(|answer| answer.as_bool()) == Some(true)
}

#[cfg(not(target_arch = "wasm32"))]
fn is_back_visit() -> bool {
    false
}

pub fn open_list_place(key: &str) -> Option<ListPlace> {
    if is_back_visit() {
        return MEMORY.with_borrow(|memory| memory.find_place(key, get_now()));
    }
    MEMORY.with_borrow_mut(|memory| memory.take_list(key));
    None
}

pub fn save_list_place(key: &str, place: ListPlace) {
    if cfg!(target_arch = "wasm32") {
        MEMORY.with_borrow_mut(|memory| memory.save_place(key, place, get_now()));
    }
}

pub fn find_list_rows<T: Clone + 'static>(key: &str) -> Option<T> {
    MEMORY.with_borrow(|memory| memory.find_rows(key))
}

pub fn save_list_rows<T: 'static>(key: &str, rows: T) {
    MEMORY.with_borrow_mut(|memory| memory.save_rows(key, rows));
}

pub fn delete_list_memory() {
    MEMORY.take();
}

#[cfg(test)]
#[path = "list_memory_tests.rs"]
mod tests;
