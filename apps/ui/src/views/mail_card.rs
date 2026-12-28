use dioxus::prelude::*;

use crate::api::mail_calls::load_mail_choices;
use crate::api::mail_calls::save_mail_choice;
use crate::api::mail_calls::MailChoices;
use crate::api::mail_calls::MailKind;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::show_asked_part;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::switch::ShowSwitch;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;

const ROWS: [(MailKind, &str); 5] = [
    (MailKind::Due, "When it is time to post"),
    (MailKind::Daily, "What needs you, once a day"),
    (MailKind::Weekly, "What competitors changed, on Monday"),
    (MailKind::Work, "When a teammate gives you work"),
    (MailKind::Trial, "About your trial"),
];

#[component]
pub fn ShowMailCard() -> Element {
    let answer = use_api(load_mail_choices);
    let mut saved = use_signal(|| None::<MailChoices>);
    let attempt = use_attempt();
    let has_plan = use_session().can_choose_plan();
    use_effect(move || {
        if answer.read().is_some() {
            show_asked_part("emails");
        }
    });
    let loaded = || answer.read().as_ref()?.clone().ok();
    let Some(choices) = saved().or_else(loaded).filter(|choices| choices.has_mail) else {
        return rsx! {};
    };
    rsx! {
        div { id: "emails", tabindex: "-1", class: "scroll-mt-20 outline-none",
            ShowCard {
                ShowMailHead {}
                ShowCardContent { class: "space-y-2",
                    for (kind, label) in ROWS.into_iter().filter(|(kind, _)| has_plan || *kind != MailKind::Trial) {
                        ShowMailRow { key: "{label}", label, is_on: !choices.stopped.contains(&kind),
                            on_toggle: move |is_on| attempt.start(async move {
                                saved.set(Some(save_mail_choice(kind, is_on).await?));
                                Ok(())
                            })
                        }
                    }
                    if !choices.is_confirmed {
                        p { class: "text-sm text-muted-foreground", "We send them after you confirm your email" }
                    }
                    ShowProblemBox { attempt }
                }
            }
        }
    }
}

#[component]
fn ShowMailRow(label: &'static str, is_on: bool, on_toggle: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "flex min-h-11 items-center justify-between gap-4",
            span { class: "text-base text-foreground", "{label}" }
            ShowSwitch { label, is_on, on_toggle }
        }
    }
}

#[component]
fn ShowMailHead() -> Element {
    rsx! {
        ShowCardHeader {
            div { class: "flex items-center gap-2",
                div { class: "text-muted-foreground", ShowIcon { name: IconName::Inbox } }
                h2 { class: "font-semibold", "Emails" }
            }
        }
    }
}
