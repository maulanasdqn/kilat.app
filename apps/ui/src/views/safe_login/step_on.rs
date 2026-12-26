use dioxus::prelude::*;

use crate::api::safe_login::create_spare_codes;
use crate::api::safe_login::create_step_key;
use crate::api::safe_login::stop_second_step;
use crate::api::safe_login::OwnerProof;
use crate::api::safe_login::SecondStep;
use crate::api::safe_login::StepKey;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::publish::TITLE;
use crate::views::safe_login::code_question::ShowCodeQuestion;
use crate::views::safe_login::row::ShowRow;
use crate::views::safe_login::words::format_codes_left;
use crate::views::safe_login::words::format_step_start;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepWish {
    Codes,
    Phone,
    Off,
}

impl StepWish {
    fn get_title(self) -> &'static str {
        match self {
            Self::Codes => "Type a code to get new backup codes",
            Self::Phone => "Type a code from the old phone",
            Self::Off => "Type a code to turn it off",
        }
    }
}

#[component]
pub fn ShowStepOn(
    step: SecondStep,
    fresh: Signal<Option<StepKey>>,
    on_codes: EventHandler<Vec<String>>,
    on_off: EventHandler<()>,
) -> Element {
    let mut wish = use_signal(|| None::<StepWish>);
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "The second step is on" }
            p { class: "text-base leading-6 text-foreground/80", "{format_step_start(&step)}" }
        }
        div { class: "divide-y divide-border border-y border-border",
            ShowRow { title: "Backup codes", detail: format_codes_left(step.spare_codes), label: "Get new codes", on_open: move |()| wish.set(Some(StepWish::Codes)) }
            ShowRow { title: "New phone", detail: "Add kilat to the code app there", label: "Move it", on_open: move |()| wish.set(Some(StepWish::Phone)) }
            ShowRow { title: "Turn it off", detail: "Then your password is enough", label: "Turn off", on_open: move |()| wish.set(Some(StepWish::Off)) }
        }
        p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "For each of these, kilat asks for a code first. After a change, we send you an email" }
        if let Some(open) = wish() {
            ShowWishSheet { wish: open, fresh, on_codes, on_off: move |()| { wish.set(None); on_off.call(()); }, on_close: move |()| wish.set(None) }
        }
    }
}

#[component]
fn ShowWishSheet(
    wish: StepWish,
    fresh: Signal<Option<StepKey>>,
    on_codes: EventHandler<Vec<String>>,
    on_off: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let start = move |code: String| {
        let mut fresh = fresh;
        attempt.start(async move {
            let proof = OwnerProof::Code(code);
            match wish {
                StepWish::Codes => on_codes.call(create_spare_codes(proof).await?),
                StepWish::Phone => fresh.set(Some(create_step_key(proof).await?)),
                StepWish::Off => {
                    stop_second_step(proof).await?;
                    on_off.call(());
                }
            }
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: wish.get_title(), on_close,
            ShowSheetHead { title: wish.get_title(), on_close }
            ShowCodeQuestion { attempt, hint: "Open your code app, and look for kilat", on_code: start }
        }
    }
}
