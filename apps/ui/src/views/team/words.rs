use crate::api::team::Invite;
use crate::api::team::Team;
use crate::api::team::TeamPerson;
use crate::api::team::TeamRole;
use crate::api::team::YesGuest;
use crate::views::plan::format_people;

const YOU: &str = "You";
const A_BRAND: &str = "a brand";

pub fn format_person_name(person: &TeamPerson) -> String {
    if person.is_you {
        YOU.to_string()
    } else {
        person.email.clone()
    }
}

pub fn format_work(role: TeamRole) -> &'static str {
    match role {
        TeamRole::Owner => "Can do everything and pays the plan",
        TeamRole::Editor => "Makes and plans posts",
    }
}

pub fn format_guest_work(guest: &YesGuest) -> &'static str {
    if guest.is_stopped {
        "Stopped these emails"
    } else {
        "Says yes or no by email, with no account"
    }
}

pub fn find_person_action(team: &Team, person: &TeamPerson) -> Option<&'static str> {
    match person.role {
        TeamRole::Owner => None,
        TeamRole::Editor if person.is_you => Some("Leave"),
        TeamRole::Editor => team.is_owner().then_some("Change"),
    }
}

pub fn build_end_words(person: &TeamPerson) -> [String; 3] {
    if person.is_you {
        let weekly = if person.has_weekly {
            "The owner gets the posts that kilat makes each week. "
        } else {
            ""
        };
        return [
            "Leave the team?".to_string(),
            format!(
                "You cannot open the brands of this team after that. Your posts stay in the team. \
                 {weekly}Your account stays yours"
            ),
            "Leave the team".to_string(),
        ];
    }
    let weekly = if person.has_weekly {
        "kilat makes the posts of each week for you then. "
    } else {
        ""
    };
    [
        format!("Remove {}?", person.email),
        format!(
            "This person cannot open your brands after that. The posts that they made stay here, \
             and we remind you about the planned ones. {weekly}We tell them in an email"
        ),
        "Remove from the team".to_string(),
    ]
}

pub fn format_people_limit(max: i64) -> String {
    format!("Your plan is for {}", format_people(max))
}

pub fn format_join_title(invite: &Invite) -> String {
    let brand = invite.brand_name.as_deref().unwrap_or(A_BRAND);
    format!("Make posts for {brand}")
}

pub fn format_join_detail(invite: &Invite) -> String {
    let Invite {
        email,
        sender_email,
        ..
    } = invite;
    format!("{sender_email} wants you in the team. You log in with {email}")
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
