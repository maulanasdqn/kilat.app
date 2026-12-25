use dioxus::prelude::*;

use crate::api::plan_calls::send_post_link;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::video_types::VideoFile;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::find_late_price;
use crate::views::create::use_price_turn;
use crate::views::publish::computer_open::NamedFile;
use crate::views::publish::computer_turn::SiteTurn;
use crate::views::publish::computer_words::format_file_kind;
use crate::views::publish::computer_words::format_open_help;
use crate::views::publish::computer_words::format_planned_line;
use crate::views::publish::computer_words::has_only_videos;
use crate::views::publish::computer_words::has_video_file;
use crate::views::publish::place_words::WordTurn;
use crate::views::publish::post_loader::use_posted_turn;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::round_words::format_turn_title;
use crate::views::publish::send_buttons::SendTurns;
use crate::views::publish::send_buttons::ShowSendButtons;
use crate::views::publish::time_sheet::format_time_action;
use crate::views::publish::time_sheet::ShowTimeSheet;
use crate::views::video::find_video_choice;

const HELP: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const ROW: &str = "flex flex-wrap items-center justify-between gap-x-6 border-b border-border py-2";
const ACTION: &str = "min-h-11 cursor-pointer text-base font-semibold text-foreground \
    underline underline-offset-4 disabled:opacity-60";
const MAILED: &str = "Look in your email on your phone";

#[derive(Clone, Copy, PartialEq)]
struct LinkMail {
    attempt: Attempt,
    is_sent: Signal<bool>,
    send: Callback<()>,
}

fn use_link_mail(id: String) -> LinkMail {
    let attempt = use_attempt();
    let mut is_sent = use_signal(|| false);
    let send = use_callback(move |()| {
        let id = id.clone();
        attempt.start(async move {
            send_post_link(&id).await?;
            is_sent.set(true);
            Ok(())
        });
    });
    LinkMail {
        attempt,
        is_sent,
        send,
    }
}

#[component]
pub fn ShowComputerStart(
    post: Post,
    place: PostPlace,
    file: Option<VideoFile>,
    files: Vec<NamedFile>,
    words: WordTurn,
    turn: SiteTurn,
    on_change: EventHandler<Post>,
) -> Element {
    let name = place.get_name();
    let mail = use_link_mail(post.id.clone());
    let has_site = !has_only_videos(place) || has_video_file(&files);
    let choice = file.as_ref().and_then(find_video_choice);
    let price = use_price_turn(&post, on_change);
    let sent = post.clone();
    let on_send = use_callback(move |()| match find_late_price(&sent) {
        Some(late) => on_change.call(late),
        None => turn.open.call(()),
    });
    let labels = (
        format!("Open {name}"),
        format!("Open {name} with the long words"),
    );
    let help = format_open_help(&format_file_kind(&files), !files.is_empty());
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowPostTitle { title: format_turn_title(&post, place) }
            p { class: "text-base leading-6 text-muted-foreground", "{format_planned_line(&post)}" }
        }
        div { class: "flex flex-col gap-3",
            if has_site {
                ShowSendButtons { post: post.clone(), place, choice, turns: SendTurns { words, price }, labels, on_send, on_change }
                p { class: HELP, "{help}" }
            } else {
                ShowPhoneOnly { name, can_mail: post.can_remind, mail }
            }
        }
        ShowOtherWays { post, place, mail, has_mail_row: has_site, on_change }
    }
}

#[component]
fn ShowPhoneOnly(name: &'static str, can_mail: bool, mail: LinkMail) -> Element {
    let is_sent = (mail.is_sent)();
    let label = if is_sent {
        "Send it again"
    } else {
        "Email me the link"
    };
    rsx! {
        p { class: "text-base font-semibold leading-6 text-foreground", "Post a picture on {name} from your phone" }
        if can_mail {
            ShowProblemBox { attempt: mail.attempt }
            button { r#type: "button", class: MAIN, disabled: mail.attempt.is_running(), onclick: move |_| mail.send.call(()), "{label}" }
            p { role: "status", class: HELP, if is_sent { "{MAILED}" } else { "The link opens this post on your phone" } }
        } else {
            p { class: HELP, "Open kilat on your phone, and post it there" }
        }
    }
}

#[component]
fn ShowOtherWays(
    post: Post,
    place: PostPlace,
    mail: LinkMail,
    has_mail_row: bool,
    on_change: EventHandler<Post>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let attempt = use_attempt();
    let save = use_posted_turn((&post.id, place), attempt, on_change);
    let name = place.get_name();
    let later = format_time_action(&post);
    let is_sent = (mail.is_sent)();
    let (line, action) = if is_sent {
        (MAILED, "Send it again")
    } else {
        ("I want to use my phone", "Email me the link")
    };
    rsx! {
        div { class: "flex flex-col border-t border-border",
            if has_mail_row && post.can_remind {
                ShowProblemBox { attempt: mail.attempt }
                ShowWay { line, action, is_live: true, is_running: mail.attempt.is_running(), on_click: mail.send }
            }
            ShowWay { line: "Not now", action: later, on_click: move |()| is_open.set(true) }
            ShowProblemBox { attempt }
            ShowWay { line: "It is on {name} now", action: "I posted it", is_running: attempt.is_running(), on_click: save }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowWay(
    line: String,
    action: &'static str,
    #[props(default)] is_running: bool,
    #[props(default)] is_live: bool,
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: ROW,
            p { role: is_live.then_some("status"), class: "text-base leading-6 text-foreground", "{line}" }
            button { r#type: "button", class: ACTION, disabled: is_running, onclick: move |_| on_click.call(()), "{action}" }
        }
    }
}
