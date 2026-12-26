use crate::api::team::Team;
use crate::api::yes_calls::YesRule;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleChoice {
    pub rule: YesRule,
    pub label: String,
    pub line: &'static str,
}

const ALONE: &str = "Posts go out on their day, with no email first";
const ONE_YES: &str = "Each post of the others waits for one yes";
const YOUR_YES: &str = "Each post of the others waits for your yes. We email you";
const GUEST_YES: &str = "Each post waits for this yes, also yours";
const GUESTS_YES: &str = "Each post waits for one yes, also yours";
const OWN_DAY: &str = "Posts go out on their day";

pub fn format_yes_people(guests: &[String]) -> String {
    match guests {
        [] => "You".to_string(),
        [guest] => format!("You or {guest}"),
        guests => format!("You or {} others", guests.len()),
    }
}

pub fn format_guests(guests: &[String]) -> String {
    match guests {
        [guest] => guest.clone(),
        guests => format!("One of {} others", guests.len()),
    }
}

fn build_choice(rule: YesRule, label: String, line: &'static str) -> RuleChoice {
    RuleChoice { rule, label, line }
}

pub fn list_rule_choices(has_editor: bool, guests: &[String]) -> Vec<RuleChoice> {
    let line = if guests.len() > 1 {
        GUESTS_YES
    } else {
        GUEST_YES
    };
    let guest = build_choice(YesRule::Guest, format_guests(guests), line);
    let guest = (!guests.is_empty()).then_some(guest);
    if !has_editor {
        let alone = build_choice(YesRule::Nobody, "You".to_string(), ALONE);
        return guest.into_iter().chain([alone]).collect();
    }
    let line = if guests.is_empty() { YOUR_YES } else { ONE_YES };
    let team = build_choice(YesRule::Team, format_yes_people(guests), line);
    let maker = "The person who made it".to_string();
    let maker = build_choice(YesRule::Nobody, maker, OWN_DAY);
    [Some(team), guest, Some(maker)]
        .into_iter()
        .flatten()
        .collect()
}

pub fn format_team_rule(rule: YesRule, guests: &[String]) -> Option<String> {
    let people = match (rule, guests) {
        (YesRule::Nobody, _) => return None,
        (YesRule::Guest, guests) => format_guests(guests),
        (YesRule::Team, []) => "The owner".to_string(),
        (YesRule::Team, [guest]) => format!("The owner or {guest}"),
        (YesRule::Team, guests) => format!("The owner or one of {} others", guests.len()),
    };
    Some(format!("{people} says yes to each post"))
}

pub fn format_planned_asks(count: usize, reader: Option<&str>) -> String {
    let start = match count {
        1 => "1 planned post waits".to_string(),
        count => format!("{count} planned posts wait"),
    };
    match reader {
        Some(reader) => format!("{start} for the yes of {reader}"),
        None => format!("{start} for your yes"),
    }
}

pub fn find_guest_work(team: &Team) -> &'static str {
    match (team.yes_rule, team.guests.is_empty(), team.people.len() > 1) {
        (YesRule::Guest, ..) | (_, true, false) => {
            "This person needs no account. Each post waits for one yes, also yours"
        }
        (YesRule::Team, ..) | (_, true, true) => {
            "This person needs no account. Each post of your team waits for one yes. \
             Your own posts do not wait"
        }
        (YesRule::Nobody, false, _) => {
            "This person needs no account. No post waits now. You can change that on this page"
        }
    }
}

pub fn find_guest_end(team: &Team) -> &'static str {
    match (team.guests.len(), team.yes_rule, team.people.len() > 1) {
        (0 | 1, YesRule::Guest, false) => {
            "The links in their emails stop at once. Your next posts go out on their day. \
             Posts that wait now stay here for your yes"
        }
        (0 | 1, ..) => {
            "The links in their emails stop at once. Posts that wait stay here for your yes"
        }
        _ => "The links in their emails stop at once. The others can still say yes",
    }
}

#[cfg(test)]
#[path = "rule_words_tests.rs"]
mod tests;
