use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::Language;
use crate::api::brand_types::LanguageRequest;
use crate::api::client::update_json;
use crate::browser::scroll_to_part;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::country_words::format_countries;
use crate::views::market::use_market;
use crate::views::own_brands::brand_page::move_focus;
use crate::views::own_brands::brand_page::BrandForm;
use crate::views::own_brands::brand_page_words::BrandLine;

const BOX_ID: &str = "language-box";
const SHEET_MILLIS: u32 = 300;
const CHANGE: &str = "min-h-12 min-w-fit flex-1 cursor-pointer rounded-lg bg-primary px-3 \
    text-base font-semibold text-primary-foreground hover:bg-primary/85 disabled:opacity-60";
const LEAVE: &str = "min-h-12 min-w-fit flex-1 cursor-pointer rounded-lg border \
    border-foreground/40 px-3 text-base font-semibold text-foreground hover:bg-background \
    disabled:opacity-60";

pub fn show_country_saved(form: &BrandForm) {
    if form.wanted.peek().is_none() {
        let text = "Saved. We look for ads there";
        form.toasts.show(IconName::CircleCheck, text);
        return;
    }
    spawn_forever(async move {
        wait_for_millis(SHEET_MILLIS).await;
        scroll_to_part(BOX_ID);
    });
}

#[component]
pub fn ShowLanguageBox(form: BrandForm, language: String) -> Element {
    let attempt = use_attempt();
    let chosen = use_market().list_chosen();
    let is_open = (form.open)() == Some(BrandLine::Language);
    let wanted = (form.wanted)().filter(|_| !is_open && !language.is_empty());
    let Some(Language { code, name }) = wanted else {
        return rsx! {};
    };
    let place = format_countries(chosen.get(..1).unwrap_or_default());
    let is_running = attempt.is_running() || form.attempt.is_running();
    let choose = move |language: String, done: String| {
        attempt.start(async move {
            let body = LanguageRequest { language };
            let brand = update_json::<_, Brand>("/brand/language", &body).await?;
            form.set_language(brand);
            move_focus(BrandLine::Language.id());
            if form.old_language.peek().is_none() {
                let text = format!("Saved. kilat writes in {done}");
                form.toasts.show(IconName::CircleCheck, text);
            }
            Ok(())
        });
    };
    let title = format!("Write in {name}");
    let same = language.clone();
    rsx! {
        div { id: BOX_ID, tabindex: "-1", role: "group", aria_label: "{title} from now on?", class: "mb-4 flex flex-col gap-4 rounded-lg bg-muted p-4 outline-none",
            div { class: "flex flex-col gap-1",
                p { class: "text-[1.0625rem] font-semibold leading-6 text-foreground", "{title} from now on?" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/85", "Your buyers live in {place} now. The posts that you have stay in {language}" }
            }
            ShowProblemBox { attempt }
            div { class: "flex flex-wrap gap-3",
                button { r#type: "button", class: CHANGE, disabled: is_running, onclick: move |_| choose(code.clone(), name.clone()), "{title}" }
                button { r#type: "button", class: LEAVE, disabled: is_running, onclick: move |_| choose((form.saved)().language.unwrap_or_default(), same.clone()), "Keep {language}" }
            }
        }
    }
}
