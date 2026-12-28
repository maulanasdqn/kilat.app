#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeWork {
    pub has_items: Option<bool>,
    pub has_video: bool,
    pub open_bills: usize,
    pub has_cards: bool,
}

impl HomeWork {
    pub fn is_calm(self) -> bool {
        self.has_items == Some(false) && !self.has_video && !self.has_other_work()
    }

    pub fn has_other_work(self) -> bool {
        self.open_bills > 0 || self.has_cards
    }
}

#[cfg(test)]
#[path = "home_work_tests.rs"]
mod tests;
