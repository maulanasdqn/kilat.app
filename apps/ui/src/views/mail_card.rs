use dioxus::prelude::*;

use crate::api::mail_calls::load_mail_choices;
use crate::api::mail_calls::save_mail_choice;
use crate::api::mail_calls::MailChoices;
use crate::api::mail_calls::MailKind;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::switch::ShowSwitch;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;

const ROWS: [(MailKind, &str); 4] = [
    (MailKind::Due, "When it is time to post"),
    (MailKind::Daily, "What needs you, once a day"),
    (MailKind::Weekly, "What competitors changed, on Monday"),
    (MailKind::Trial, "Before your trial ends"),
];

#[component]
pub fn ShowMailCard() -> Element {
    let answer = use_api(load_mail_choices);
    let mut saved = use_signal(|| None::<MailChoices>);
    let attempt = use_attempt();
    let has_plan = use_session().can_choose_plan();
    let loaded = || answer.read().as_ref()?.clone().ok();
    let Some(choices) = saved().or_else(loaded).filter(|choices| choices.has_mail) else {
        return rsx! {};
    };
    rsx! {
        ShowCard {
            ShowCardHeader {
                div { class: "flex items-center gap-2",
                    div { class: "text-muted-foreground", ShowIcon { name: IconName::Inbox } }
                    h3 { class: "font-semibold", "Emails" }
                }
            }
            ShowCardContent { class: "space-y-2",
                for (kind, label) in ROWS.into_iter().filter(|(kind, _)| has_plan || *kind != MailKind::Trial) {
                    div { key: "{label}", class: "flex min-h-11 items-center justify-between gap-4",
                        span { class: "text-base text-foreground", "{label}" }
                        ShowSwitch {
                            label,
                            is_on: !choices.stopped.contains(&kind),
                            on_toggle: move |is_on| attempt.start(async move {
                                saved.set(Some(save_mail_choice(kind, is_on).await?));
                                Ok(())
                            }),
                        }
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
