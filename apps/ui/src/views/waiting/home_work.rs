#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeWork {
    pub has_items: Option<bool>,
    pub has_video: bool,
}

impl HomeWork {
    pub fn is_calm(self) -> bool {
        self.has_items == Some(false) && !self.has_video
    }
}

#[cfg(test)]
#[path = "home_work_tests.rs"]
mod tests;
