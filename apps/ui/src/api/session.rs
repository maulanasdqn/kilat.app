use std::future::Future;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::account_types::MoveVisit;
use crate::api::account_types::Person;
use crate::api::account_types::PlanEnd;
use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::connection::get_old_count;
use crate::api::connection::read_loss;
use crate::api::connection::save_signed_in;
use crate::api::credit_calls::save_trial_end;
use crate::api::early::use_early_answers;
use crate::api::first_look::use_first_look;
use crate::api::new_brand::open_new_brand;
use crate::api::plan_calls::save_first_zone;
use crate::api::word_store::delete_all_words;
use crate::api::word_store::save_word_brand;
use crate::api::word_store::set_word_owner;
use crate::browser::delete_old_connection;
use crate::browser::has_login_note;
use crate::browser::save_login_note;

pub const ACCOUNT_PATH: &str = "/account";
const MOVE_SEEN_PATH: &str = "/move/seen";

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
    pub has_old_login: Signal<bool>,
    pub typed: TypedLogin,
}

#[derive(Clone, Copy)]
pub struct TypedLogin {
    pub email: Signal<String>,
    pub password: Signal<String>,
}

impl TypedLogin {
    pub fn delete_words(mut self) {
        self.email.set(String::new());
        self.password.set(String::new());
    }
}

impl Session {
    pub fn open(mut self, person: Person) {
        save_signed_in(true);
        save_login_note();
        set_word_owner(&person.email);
        save_word_brand(person.brand.extra_brand_id.as_deref());
        self.typed.delete_words();
        if !person.brand.has_time_zone {
            spawn_forever(save_first_zone());
        }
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

    pub fn has_brands(&self) -> bool {
        self.person()
            .is_some_and(|person| person.brand.brand_count > 1)
    }

    pub fn count_brands(&self) -> i64 {
        let count = self.person().map(|person| person.brand.brand_count);
        i64::try_from(count.unwrap_or(1)).unwrap_or(1)
    }

    pub fn is_brand_waiting(&self) -> bool {
        self.person().is_some_and(|person| person.brand.is_waiting)
    }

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

    pub fn find_plan_end(&self) -> Option<PlanEnd> {
        self.person()?.features.plan_end
    }

    pub async fn save_end_seen(mut self) {
        if save_trial_end().await.is_err() {
            return;
        }
        if let Visit::Person(person) = &mut *self.visit.write() {
            person.features.plan_end = Some(PlanEnd::Seen);
        }
    }

    pub fn has_new_move(&self) -> bool {
        self.person()
            .is_some_and(|person| person.features.move_visit == Some(MoveVisit::New))
    }

    pub async fn save_move_seen(mut self) {
        if !self.has_new_move() || send_quiet(MOVE_SEEN_PATH, &()).await.is_err() {
            return;
        }
        if let Visit::Person(person) = &mut *self.visit.write() {
            person.features.move_visit = Some(MoveVisit::Seen);
        }
    }

    pub async fn refresh(mut self) {
        save_signed_in(false);
        let visit = load_visit().await;
        if let Visit::Person(person) = visit {
            return self.open(person);
        }
        if has_login_note().await {
            self.has_old_login.set(true);
        }
        let is_visitor = *self.visit.peek() == Visit::Visitor;
        if !(is_visitor && matches!(visit, Visit::Failed(_))) {
            self.visit.set(visit);
        }
    }

    pub async fn close(mut self) -> Result<(), ApiError> {
        delete_quiet("/account/session").await?;
        save_signed_in(false);
        delete_all_words();
        self.has_old_login.set(true);
        self.visit.set(Visit::Visitor);
        Ok(())
    }
}

async fn load_visit() -> Visit {
    match fetch_json::<Person>(ACCOUNT_PATH).await {
        Ok(person) if open_new_brand(&person) => Visit::Loading,
        Ok(person) => Visit::Person(person),
        Err(error) if error.is_signed_out() => Visit::Visitor,
        Err(error) => Visit::Failed(error),
    }
}

pub fn install_session() -> Session {
    let is_new_visitor = use_first_look();
    let early = use_early_answers();
    let visit = use_signal(|| match early.find::<Person>(ACCOUNT_PATH) {
        Some(person) if !open_new_brand(&person) => Visit::Person(person),
        None if is_new_visitor => Visit::Visitor,
        _ => Visit::Loading,
    });
    let has_old_login = use_signal(|| false);
    let typed = TypedLogin {
        email: use_signal(String::new),
        password: use_signal(String::new),
    };
    let session = Session {
        visit,
        has_old_login,
        typed,
    };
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
    let mut has_old = use_signal(|| false);
    let mut answer = use_resource(move || {
        let count = get_old_count();
        let work = fetch();
        async move {
            let answer = work.await;
            if get_old_count() != count {
                has_old.set(true);
            }
            answer
        }
    });
    use_effect(move || {
        if read_loss().is_none() && *has_old.peek() {
            has_old.set(false);
            answer.restart();
        }
    });
    answer
}
