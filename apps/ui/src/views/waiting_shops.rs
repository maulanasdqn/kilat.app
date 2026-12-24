use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::follow_calls::delete_waiting_shop;
use crate::api::follow_calls::save_follow_name;
use crate::api::shop_types::WaitingShop;
use crate::api::shop_types::WaitingState;
use crate::browser::wait_for_millis;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;

const POLL_MILLIS: u32 = 4_000;

pub fn use_waiting_shops(
    version: Signal<i32>,
    on_change: EventHandler<()>,
) -> Signal<Vec<WaitingShop>> {
    let mut rows = use_signal(Vec::new);
    use_resource(move || {
        version();
        async move {
            loop {
                let found = fetch_json::<Vec<WaitingShop>>("/shops/waiting").await;
                let found = found.unwrap_or_default();
                let has_reading = found.iter().any(|row| row.state == WaitingState::Reading);
                let is_shorter = found.len() < rows.peek().len();
                rows.set(found);
                if is_shorter {
                    on_change.call(());
                }
                if !has_reading {
                    return;
                }
                wait_for_millis(POLL_MILLIS).await;
            }
        }
    });
    rows
}

#[component]
pub fn ShowWaitingShops(rows: Vec<WaitingShop>, on_change: EventHandler<()>) -> Element {
    rsx! {
        for row in rows {
            if row.state == WaitingState::Failed {
                ShowUnreadShop { key: "{row.domain}", row, on_change }
            } else if row.state == WaitingState::NoAnswer {
                ShowQuietShop { key: "{row.domain}", domain: row.domain, on_change }
            } else {
                div { key: "{row.domain}", class: "border-b border-border py-4",
                    p { class: "break-words text-base font-semibold text-foreground", "{row.domain}" }
                    p { role: "status", class: "text-[0.9375rem] leading-6 text-muted-foreground",
                        if row.state == WaitingState::Email { "Open the link in our email. Then kilat follows this shop" } else { "kilat reads this shop now. About two minutes" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowQuietShop(domain: String, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let wanted = domain.clone();
    let delete = move |_| {
        let domain = wanted.clone();
        attempt.start(async move {
            delete_waiting_shop(&domain).await?;
            on_change.call(());
            Ok(())
        });
    };
    rsx! {
        div { class: "flex items-center gap-4 border-b border-border py-4",
            div { class: "min-w-0 flex-1",
                p { class: "break-words text-base font-semibold text-foreground", "{domain} did not answer" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "We try again tonight" }
                ShowProblemBox { attempt }
            }
            button { r#type: "button", class: "min-h-11 shrink-0 cursor-pointer text-[0.9375rem] font-semibold text-foreground hover:underline disabled:opacity-60", disabled: attempt.is_running(), onclick: delete, "Remove it" }
        }
    }
}

#[component]
fn ShowUnreadShop(row: WaitingShop, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let start_name = row.name.clone();
    let name = use_signal(move || start_name);
    let domain = row.domain.clone();
    let follow = move |event: FormEvent| {
        event.prevent_default();
        let domain = domain.clone();
        attempt.start(async move {
            save_follow_name(name()).await?;
            delete_waiting_shop(&domain).await?;
            on_change.call(());
            Ok(())
        });
    };
    let domain = row.domain.clone();
    let delete = move |_| {
        let domain = domain.clone();
        attempt.start(async move {
            delete_waiting_shop(&domain).await?;
            on_change.call(());
            Ok(())
        });
    };
    rsx! {
        form { class: "my-3 flex flex-col gap-4 rounded-lg bg-muted p-5", onsubmit: follow,
            div {
                p { class: "break-words text-lg font-bold leading-6 text-foreground", "kilat cannot read {row.domain}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "It reads Shopify shops today. You can still follow the ads of this brand" }
            }
            ShowProblemBox { attempt }
            ShowTextField { id: "brand-{row.domain}", label: "Name of the brand", value: name }
            ShowSubmitButton { label: "Follow its ads", is_running: attempt.is_running() }
            button { r#type: "button", class: TEXT_LINK, disabled: attempt.is_running(), onclick: delete, "Remove it" }
        }
    }
}
