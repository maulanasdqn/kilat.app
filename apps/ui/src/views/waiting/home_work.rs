#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeWork {
    pub has_items: Option<bool>,
    pub has_video: bool,
    pub open_bills: usize,
}

impl HomeWork {
    pub fn is_calm(self) -> bool {
        self.has_items == Some(false) && !self.has_video && self.open_bills == 0
    }
}

#[cfg(test)]
#[path = "home_work_tests.rs"]
mod tests;
