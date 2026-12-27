use dioxus::prelude::*;

use crate::views::plan::use_open_bill;
use crate::views::plan::ShowBillCard;
use crate::views::waiting::home_work::HomeWork;

#[component]
pub fn ShowHomeBill(mut work: Signal<HomeWork>) -> Element {
    let bill = use_open_bill();
    let count = usize::from(bill.read().is_some());
    use_effect(use_reactive!(|count| {
        if work.peek().open_bills != count {
            work.write().open_bills = count;
        }
    }));
    let Some(bill) = bill() else {
        return rsx! {};
    };
    rsx! {
        div { class: "mt-4", ShowBillCard { bill } }
    }
}
