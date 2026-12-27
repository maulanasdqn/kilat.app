use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::safe_login::delete_device;
use crate::api::safe_login::list_devices;
use crate::api::safe_login::Device;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::safe_login::row::ShowRow;
use crate::views::safe_login::words::format_device_name;
use crate::views::safe_login::words::format_device_use;
use crate::views::safe_login::words::format_others;

const REMINDERS: &str = "A phone that you log out gets no reminders from kilat";

#[component]
pub fn ShowDevices() -> Element {
    let mut answer = use_api(list_devices);
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: Route::OwnAccount {}, label: "Your account" }
            div { class: "flex flex-col gap-2",
                h1 { tabindex: "-1", class: "{TITLE} outline-none", "Your devices" }
                p { class: "text-base leading-6 text-foreground/80", "You are logged in here. If you do not know one of them, log it out, and set a new password" }
            }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(devices)) => rsx! { ShowDeviceList { devices, on_change: move |()| answer.restart() } },
            }
        }
    }
}

#[component]
fn ShowDeviceList(devices: Vec<Device>, on_change: EventHandler<()>) -> Element {
    let mut asked = use_signal(|| None::<Option<Device>>);
    let others = devices.iter().filter(|device| !device.is_this).count();
    rsx! {
        div { class: "divide-y divide-border border-y border-border",
            for device in devices {
                ShowRow {
                    key: "{device.id}",
                    title: format_device_name(&device),
                    detail: format_device_use(&device),
                    label: (!device.is_this).then_some("Log out"),
                    on_open: move |()| asked.set(Some(Some(device.clone()))),
                }
            }
        }
        if others > 1 {
            button { r#type: "button", class: SECOND, onclick: move |_| asked.set(Some(None)), "{format_others(others)}" }
        }
        if let Some(device) = asked() {
            ShowLogOutSheet { device, others, on_change, on_close: move |()| asked.set(None) }
        }
    }
}

#[component]
fn ShowLogOutSheet(
    device: Option<Device>,
    others: usize,
    on_change: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let toasts = use_toasts();
    let id = device.as_ref().map(|device| device.id.clone());
    let title = device.as_ref().map_or_else(
        || format!("{}?", format_others(others)),
        |device| format!("Log out {}?", format_device_name(device)),
    );
    let start = move |()| {
        let id = id.clone();
        attempt.start(async move {
            delete_device(id).await?;
            toasts.show(IconName::CircleCheck, "It must log in again now");
            on_change.call(());
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title, on_close }
            p { class: "text-base leading-6 text-foreground/80", "{REMINDERS}" }
            ShowProblemBox { attempt }
            ShowLongPress { label: "Log out", class: "{MAIN} rounded-md px-3", disabled: attempt.is_running(), on_done: start }
        }
    }
}
