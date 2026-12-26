use crate::api::own_brand_types::PostRight;
use crate::api::session::Session;

impl Session {
    pub fn can_write(&self) -> bool {
        self.person()
            .is_some_and(|person| person.features.can_write)
    }

    pub fn has_plan(&self) -> bool {
        self.person().is_some_and(|person| person.features.has_plan)
    }

    pub fn can_choose_plan(&self) -> bool {
        self.person()
            .is_some_and(|person| person.features.has_plan && person.features.is_owner)
    }

    pub fn is_owner(&self) -> bool {
        self.person().is_some_and(|person| person.features.is_owner)
    }

    pub fn can_say_yes(&self) -> bool {
        self.is_owner() && !self.must_get_yes()
    }

    pub fn must_get_yes(&self) -> bool {
        self.person()
            .is_some_and(|person| person.brand.post_right == PostRight::AfterYes)
    }
}
