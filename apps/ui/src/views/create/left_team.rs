use dioxus::prelude::*;

use crate::api::account_types::Person;
use crate::api::session::Session;
use crate::api::session::Visit;
use crate::views::account::attempt::Problem;

const DETAIL: &str = "The posts that you made stay with the team. You can add a product of your own and make a post for it";

fn read_person(session: Session) -> Option<Person> {
    match &*session.visit.peek() {
        Visit::Person(person) => Some(person.clone()),
        _ => None,
    }
}

fn build_left_problem(old: &Person, new: &Person) -> Option<Problem> {
    let has_left = !old.features.is_owner && new.features.is_owner;
    let brand = old.brand.brand_name.as_deref().unwrap_or("this brand");
    let title = format!("You are not in the team of {brand} now");
    has_left.then(|| Problem::build(title, DETAIL))
}

pub async fn find_left_team(session: Session) -> Option<Problem> {
    let old = read_person(session).filter(|person| !person.features.is_owner)?;
    session.refresh().await;
    build_left_problem(&old, &read_person(session)?)
}

#[cfg(test)]
#[path = "left_team_tests.rs"]
mod tests;
