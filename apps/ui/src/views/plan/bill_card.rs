use dioxus::prelude::*;

use crate::api::credit_calls::load_late_bill;
use crate::api::credit_types::LateBill;
use crate::api::session::use_session;
use crate::browser::wait_for_return;
use crate::local_time::is_time_over;
use crate::route::Route;
use crate::views::plan::late_words::format_home_bill;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::BUTTON;

pub fn use_open_bill() -> Signal<Option<LateBill>> {
    let can_pay = use_session().can_choose_plan();
    let mut bill = use_signal(|| None);
    use_future(move || async move {
        if !can_pay {
            return;
        }
        loop {
            if let Ok(found) = load_late_bill().await {
                bill.set(found);
            }
            wait_for_return().await;
        }
    });
    bill
}

#[component]
pub fn ShowBillCard(bill: LateBill) -> Element {
    let price = format_bill(bill.cents, &bill.currency);
    let [title, line] = format_home_bill(&bill, is_time_over(&bill.stops_at));
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg border border-bolt bg-muted p-4", aria_label: "{title}",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
                p { class: "text-base leading-6 text-foreground/80", "{line}" }
            }
            Link { to: Route::LateBillPage {}, class: BUTTON, "Pay {price}" }
        }
    }
}
