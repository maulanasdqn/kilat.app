use std::future::Future;

use dioxus::prelude::*;

use crate::api::account_types::Person;
use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::browser::delete_old_connection;

#[derive(Clone, Debug, PartialEq)]
pub enum Visit {
    Loading,
    Visitor,
    Person(Person),
    Failed(ApiError),
}

#[derive(Clone, Copy)]
pub struct Session {
    pub visit: Signal<Visit>,
}

impl Session {
    pub fn open(mut self, person: Person) {
        self.visit.set(Visit::Person(person));
    }

    pub fn person(&self) -> Option<Person> {
        match (self.visit)() {
            Visit::Person(person) => Some(person),
            _ => None,
        }
    }

    pub fn is_team(&self) -> bool {
        self.person().is_some_and(|person| person.is_team)
    }

    pub fn can_write(&self) -> bool {
        self.person().is_some_and(|person| person.can_write)
    }

    pub async fn refresh(mut self) {
        self.visit.set(load_visit().await);
    }

    pub async fn close(mut self) -> Result<(), ApiError> {
        delete_quiet("/account/session").await?;
        self.visit.set(Visit::Visitor);
        Ok(())
    }
}

async fn load_visit() -> Visit {
    match fetch_json::<Person>("/account").await {
        Ok(person) => Visit::Person(person),
        Err(error) if error.is_signed_out() => Visit::Visitor,
        Err(error) => Visit::Failed(error),
    }
}

pub fn install_session() -> Session {
    let visit = use_signal(|| Visit::Loading);
    let session = Session { visit };
    use_effect(move || {
        delete_old_connection();
        spawn(session.refresh());
    });
    use_context_provider(|| session)
}

pub fn use_session() -> Session {
    use_context::<Session>()
}

pub fn use_api<T, F, R>(fetch: F) -> Resource<Result<T, ApiError>>
where
    T: 'static,
    F: Fn() -> R + 'static,
    R: Future<Output = Result<T, ApiError>> + 'static,
{
    use_resource(fetch)
}
