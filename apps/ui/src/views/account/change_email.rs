use dioxus::prelude::*;

use crate::api::email_change::send_email_change;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::sent_link::load_open_link;
use crate::views::account::sent_link::save_sent_link;
use crate::views::safe_login::row::ShowRow;

const LINE: &str = "break-words text-[0.9375rem] leading-[1.375rem] text-muted-foreground";
const SENT: &str = "email-sent";
const RENDER_MILLIS: u32 = 80;

fn show_field(id: &'static str) {
    spawn(async move {
        wait_for_millis(RENDER_MILLIS).await;
        move_to_field(id);
    });
}

#[derive(Clone, Copy, PartialEq)]
enum ChangeStep {
    Closed,
    Email,
    Password,
    Sent,
    SentAgain,
}

#[derive(Clone, Copy, PartialEq)]
struct EmailChange {
    email: Signal<String>,
    password: Signal<String>,
    step: Signal<ChangeStep>,
    attempt: Attempt,
}

impl EmailChange {
    fn open_password(mut self) {
        self.step.set(ChangeStep::Password);
        show_field("password");
    }

    fn send_link(mut self, old: String) {
        self.attempt.start(async move {
            let email = self.email.peek().trim().to_string();
            send_email_change(email.clone(), self.password.peek().clone()).await?;
            save_sent_link(&old, &email).await;
            let is_again = *self.step.peek() != ChangeStep::Password;
            let next = if is_again {
                ChangeStep::SentAgain
            } else {
                ChangeStep::Sent
            };
            self.step.set(next);
            if !is_again {
                show_field(SENT);
            }
            Ok(())
        });
    }

    fn send_again(self, old: String) {
        if self.password.peek().is_empty() {
            return self.open_password();
        }
        self.send_link(old);
    }

    fn restore_link(mut self, email: String) {
        self.email.set(email);
        self.step.set(ChangeStep::Sent);
    }

    fn open_email(mut self) {
        self.attempt.close_problem();
        self.password.set(String::new());
        self.step.set(ChangeStep::Email);
        show_field("new-email");
    }
}

#[component]
pub fn ShowChangeEmail(email: String) -> Element {
    let change = EmailChange {
        email: use_signal(String::new),
        password: use_signal(String::new),
        step: use_signal(|| ChangeStep::Closed),
        attempt: use_attempt(),
    };
    let old = email.clone();
    use_future(move || {
        let old = old.clone();
        async move {
            if let Some(email) = load_open_link(&old).await {
                change.restore_link(email);
            }
        }
    });
    if (change.step)() == ChangeStep::Closed {
        return rsx! {
            ShowRow { title: "Email", detail: email, label: "Change", on_open: move |()| change.open_email() }
        };
    }
    rsx! { ShowEmailForm { change, email } }
}

#[component]
fn ShowEmailForm(change: EmailChange, email: String) -> Element {
    let old = email.clone();
    let start = move |event: FormEvent| {
        event.prevent_default();
        let step = *change.step.peek();
        match step {
            ChangeStep::Closed => change.open_email(),
            ChangeStep::Email => change.open_password(),
            ChangeStep::Password => change.send_link(old.clone()),
            ChangeStep::Sent | ChangeStep::SentAgain => change.send_again(old.clone()),
        }
    };
    rsx! {
        form { method: "post", class: "flex flex-col gap-3 py-4", onsubmit: start,
            match (change.step)() {
                ChangeStep::Closed => rsx! {},
                ChangeStep::Email | ChangeStep::Password => rsx! { ShowEmailStep { change, email } },
                ChangeStep::Sent | ChangeStep::SentAgain => rsx! { ShowSentStep { change, email } },
            }
        }
    }
}

#[component]
fn ShowEmailStep(change: EmailChange, email: String) -> Element {
    let mut wanted = change.email;
    let attempt = change.attempt;
    rsx! {
        label { r#for: "new-email", class: "text-[1.0625rem] font-semibold text-foreground", "New email" }
        input {
            id: "new-email",
            name: "new-email",
            r#type: "email",
            autocomplete: "email",
            autocapitalize: "none",
            required: true,
            class: FIELD,
            value: "{wanted}",
            oninput: move |event| wanted.set(event.value()),
        }
        p { class: LINE, "We send a link to the new email. Until you open it, you log in with {email}" }
        if (change.step)() == ChangeStep::Password {
            ShowPasswordField { password: change.password, autocomplete: "current-password", is_box: true }
        }
        ShowProblemBox { attempt }
        ShowSubmitButton { label: "Send the link", is_running: attempt.is_running() }
    }
}

#[component]
fn ShowSentStep(change: EmailChange, email: String) -> Element {
    let attempt = change.attempt;
    let label = if (change.step)() == ChangeStep::SentAgain {
        "Sent again"
    } else {
        "Send it again"
    };
    rsx! {
        div { id: SENT, tabindex: "-1", role: "status", class: "flex flex-col gap-1 outline-none",
            h2 { class: "break-words text-[1.0625rem] font-semibold leading-6 text-foreground", "Look in {change.email}" }
            p { class: LINE, "Open the link there. It works for 1 day. Until then, you log in with {email}" }
            p { class: LINE, "No email after 2 minutes? Look in spam, or check the address" }
        }
        ShowProblemBox { attempt }
        ShowSubmitButton { label, is_running: attempt.is_running(), is_quiet: true }
        button { r#type: "button", class: TEXT_LINK, onclick: move |_| change.open_email(), "Use a different email" }
    }
}
