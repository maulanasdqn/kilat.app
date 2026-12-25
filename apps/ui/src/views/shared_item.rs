use dioxus::prelude::*;

use crate::api::client::send_quiet;
use crate::api::media::build_small_source;
use crate::api::shared_types::CommentDraft;
use crate::api::shared_types::LikeDraft;
use crate::api::shared_types::SharedItem;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::views::ad_list::ShowMissingPicture;
use crate::views::ad_words::format_ad_run;
use crate::views::ad_words::format_ad_title;
use crate::views::board_note::ShowNoteText;
use crate::views::text_language::find_ad_language;

const FIELD: &str = "w-full rounded-lg border border-foreground/40 bg-card px-4 text-base text-foreground outline-none placeholder:text-muted-foreground focus:border-primary";

#[component]
pub fn ShowSharedItem(item: SharedItem, token: String, visitor_id: String) -> Element {
    let mut is_writing = use_signal(|| false);
    let title = item
        .ad
        .as_ref()
        .map_or_else(|| item.title.clone(), format_ad_title);
    let lang = item.ad.as_ref().and_then(find_ad_language);
    let run = item.ad.as_ref().map(|ad| format_ad_run(ad, &[]));
    rsx! {
        article { class: "flex flex-col gap-3 border-b border-border pb-7 last:border-b-0",
            ShowSharedPicture { image: item.image_source().map(build_small_source) }
            div { class: "flex flex-col gap-1",
                h2 { class: "break-words text-xl font-bold leading-7 text-foreground", lang, "{title}" }
                if let Some(run) = run {
                    p { class: "text-base leading-6 text-muted-foreground", "{run}" }
                }
            }
            if let Some(note) = item.note.clone() {
                ShowNoteText { note }
            }
            div { class: "flex gap-2",
                ShowLikeButton { id: item.id.clone(), is_first: item.is_liked, token: token.clone(), visitor_id: visitor_id.clone() }
                button { r#type: "button", class: "h-12 shrink-0 cursor-pointer rounded-lg border border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-muted", aria_expanded: is_writing(), onclick: move |_| is_writing.toggle(), "Comment" }
            }
            if is_writing() {
                ShowCommentForm { id: item.id.clone(), token, visitor_id, on_sent: move |()| is_writing.set(false) }
            }
        }
    }
}

#[component]
fn ShowSharedPicture(image: Option<String>) -> Element {
    let mut is_broken = use_signal(|| false);
    rsx! {
        div { class: "h-[260px] w-full overflow-hidden rounded-lg bg-muted",
            if let Some(image) = image.filter(|_| !is_broken()) {
                img { class: "size-full object-cover", src: "{image}", alt: "Picture of this idea", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else {
                ShowMissingPicture {}
            }
        }
    }
}

#[component]
fn ShowLikeButton(id: String, is_first: bool, token: String, visitor_id: String) -> Element {
    let toasts = use_toasts();
    let mut is_liked = use_signal(|| is_first);
    let mut is_busy = use_signal(|| false);
    let start = move |_| {
        if visitor_id.is_empty() {
            return;
        }
        let path = format!("/shared/{token}/likes");
        let draft = LikeDraft {
            bookmark_id: id.clone(),
            visitor_id: visitor_id.clone(),
            is_liked: !is_liked(),
        };
        is_busy.set(true);
        spawn(async move {
            match send_quiet(&path, &draft).await {
                Ok(()) => is_liked.set(draft.is_liked),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_busy.set(false);
        });
    };
    let look = if is_liked() {
        "bg-muted text-foreground hover:bg-muted/70"
    } else {
        "bg-primary text-primary-foreground hover:bg-primary/85"
    };
    rsx! {
        button { r#type: "button", class: "inline-flex h-12 min-w-0 flex-1 cursor-pointer items-center justify-center gap-2 rounded-lg text-base font-semibold {look} disabled:opacity-60", aria_pressed: is_liked(), disabled: is_busy(), onclick: start,
            if is_liked() {
                ShowIcon { name: IconName::Check }
                "You like this"
            } else {
                "I like this"
            }
        }
    }
}

#[component]
fn ShowCommentForm(
    id: String,
    token: String,
    visitor_id: String,
    on_sent: EventHandler<()>,
) -> Element {
    let toasts = use_toasts();
    let mut name = use_signal(String::new);
    let mut text = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let path = format!("/shared/{token}/comments");
        let draft = CommentDraft {
            bookmark_id: id.clone(),
            visitor_id: visitor_id.clone(),
            name: name(),
            text: text(),
        };
        spawn(async move {
            match send_quiet(&path, &draft).await {
                Ok(()) => {
                    toasts.show(IconName::CircleCheck, "Sent your comment");
                    on_sent.call(());
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    rsx! {
        form { class: "flex flex-col gap-2", onsubmit: start,
            textarea { class: "{FIELD} min-h-24 py-3", aria_label: "Your comment", placeholder: "What do you think?", maxlength: 500, value: "{text}", oninput: move |event| text.set(event.value()) }
            input { class: "{FIELD} h-12", aria_label: "Your name", placeholder: "Your name (you can leave this empty)", maxlength: 60, value: "{name}", oninput: move |event| name.set(event.value()) }
            button { r#type: "submit", class: "h-12 cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "Send" }
        }
    }
}
