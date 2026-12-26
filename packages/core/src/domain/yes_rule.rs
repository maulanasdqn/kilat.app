use serde::{Deserialize, Serialize};

use super::account::MemberRole;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum YesRule {
    #[default]
    Nobody,
    Team,
    Guest,
}

impl YesRule {
    pub fn has_duty(self, role: MemberRole) -> bool {
        match self {
            Self::Nobody => false,
            Self::Team => role == MemberRole::Editor,
            Self::Guest => true,
        }
    }

    #[must_use]
    pub fn find_first(has_editor: bool) -> Self {
        if has_editor {
            Self::Team
        } else {
            Self::Guest
        }
    }

    #[must_use]
    pub fn find_last(self, has_editor: bool) -> Self {
        match self {
            Self::Guest if has_editor => Self::Team,
            Self::Guest => Self::Nobody,
            rule => rule,
        }
    }
}

#[cfg(test)]
#[path = "yes_rule_tests.rs"]
mod tests;
