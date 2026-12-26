mod guest_sheet;
mod invite_sheet;
pub mod join;
mod person_sheet;
mod words;

use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::team::load_team;
use crate::api::team::Team;
use crate::api::team::TeamInvite;
use crate::api::team::TeamPerson;
use crate::api::team::YesGuest;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::ShowBrandMark;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::team::guest_sheet::ShowGuestSheet;
use crate::views::team::invite_sheet::ShowInviteSheet;
use crate::views::team::person_sheet::ShowOpenInvite;
use crate::views::team::person_sheet::ShowPersonSheet;
use crate::views::team::words::find_person_action;
use crate::views::team::words::format_guest_work;
use crate::views::team::words::format_people_limit;
use crate::views::team::words::format_person_name;
use crate::views::team::words::format_work;
use crate::views::yes::find_guest_end;
use crate::views::yes::ShowYesRule;

const LINK: &str = "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base \
    font-semibold text-foreground hover:underline";

#[derive(Clone, PartialEq)]
enum OpenSheet {
    Invite,
    Person(TeamPerson),
    Sent(TeamInvite),
    Guest(YesGuest),
}

#[component]
pub fn ShowTeam() -> Element {
    let mut answer = use_api(load_team);
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: Route::Settings {}, label: "Settings" }
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "Your team" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(team)) => rsx! { ShowPeople { team, on_change: move |()| answer.restart() } },
            }
        }
    }
}

fn list_people(team: &Team) -> Vec<(Option<&'static str>, TeamPerson)> {
    let rows = team.people.iter().cloned();
    let rows = rows.map(|person| (find_person_action(team, &person), person));
    rows.collect()
}

#[component]
fn ShowPeople(team: Team, on_change: EventHandler<()>) -> Element {
    let mut open = use_signal(|| None::<OpenSheet>);
    let session = use_session();
    let on_change = move |()| {
        spawn(session.refresh());
        on_change.call(());
    };
    let on_close = move |()| open.set(None);
    let limit = (team.is_full() && !team.can_add_guest).then_some(team.max);
    rsx! {
        ShowTeamRows { team: team.clone(), on_open: move |sheet| open.set(Some(sheet)) }
        ShowYesRule { team: team.clone() }
        if team.can_invite || team.can_add_guest {
            ShowInviteBar { limit, on_open: move |()| open.set(Some(OpenSheet::Invite)) }
        }
        match open() {
            None => rsx! {},
            Some(OpenSheet::Invite) => rsx! { ShowInviteSheet { team, on_change, on_close } },
            Some(OpenSheet::Person(person)) => rsx! { ShowPersonSheet { person, on_change, on_close } },
            Some(OpenSheet::Guest(guest)) => rsx! { ShowGuestSheet { guest, end: find_guest_end(&team), on_change, on_close } },
            Some(OpenSheet::Sent(invite)) => rsx! { ShowOpenInvite { invite, on_change, on_close } },
        }
    }
}

#[component]
fn ShowTeamRows(team: Team, on_open: EventHandler<OpenSheet>) -> Element {
    let rows = list_people(&team);
    let is_owner = team.is_owner();
    rsx! {
        ul { class: "flex flex-col gap-5",
            for (action, person) in rows {
                ShowTeamRow {
                    key: "{person.id}",
                    title: format_person_name(&person),
                    letter: person.email.clone(),
                    detail: format_work(person.role),
                    label: action,
                    on_open: move |()| on_open.call(OpenSheet::Person(person.clone())),
                }
            }
            for invite in team.invites.clone() {
                ShowTeamRow {
                    key: "{invite.id}",
                    title: invite.email.clone(),
                    letter: invite.email.clone(),
                    detail: "Did not join yet",
                    label: Some("Change"),
                    on_open: move |()| on_open.call(OpenSheet::Sent(invite.clone())),
                }
            }
            for guest in team.guests.clone() {
                ShowTeamRow {
                    key: "{guest.id}",
                    title: guest.email.clone(),
                    letter: guest.email.clone(),
                    detail: format_guest_work(&guest),
                    label: is_owner.then_some("Change"),
                    on_open: move |()| on_open.call(OpenSheet::Guest(guest.clone())),
                }
            }
        }
    }
}

#[component]
fn ShowTeamRow(
    title: String,
    letter: String,
    detail: &'static str,
    label: Option<&'static str>,
    on_open: EventHandler<()>,
) -> Element {
    rsx! {
        li { class: "flex items-center gap-4",
            ShowBrandMark { name: letter, color: None, class: "size-12 text-lg !bg-muted !text-foreground" }
            div { class: "flex min-w-0 flex-1 flex-col",
                h2 { class: "text-base font-semibold leading-6 text-foreground [overflow-wrap:anywhere]", "{title}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{detail}" }
            }
            if let Some(label) = label {
                button { r#type: "button", class: LINK, aria_label: "{label}: {title}", onclick: move |_| on_open.call(()), "{label}" }
            }
        }
    }
}

#[component]
fn ShowInviteBar(limit: Option<i64>, on_open: EventHandler<()>) -> Element {
    let can_choose = use_session().can_choose_plan();
    rsx! {
        ShowActionBar {
            ShowMainPart {
                if let Some(max) = limit {
                    p { class: "text-base leading-6 text-foreground", "{format_people_limit(max)}" }
                    if can_choose {
                        Link { to: Route::Plans {}, class: SECOND, "See the plans" }
                    }
                } else {
                    button { r#type: "button", class: MAIN, onclick: move |_| on_open.call(()), "Invite somebody" }
                }
            }
        }
    }
}
