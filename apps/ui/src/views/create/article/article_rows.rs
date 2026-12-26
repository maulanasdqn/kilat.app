use dioxus::prelude::*;
use serde_json::json;

use crate::api::post_types::Post;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::create::article::article_words::build_copy;
use crate::views::create::article::article_words::format_source_label;
use crate::views::create::article::article_words::list_sources;
use crate::views::create::article::article_words::ArticleSource;

const ROW: &str = "flex min-h-14 w-full cursor-pointer items-center justify-between gap-4 py-3 \
    text-left text-base font-semibold text-foreground hover:underline";
const COPY_SCRIPT: &str = include_str!("copy_article.js");
pub const COPY_LABEL: &str = "Copy the text for another website";

pub fn copy_article(post: &Post) {
    let copy = build_copy(post);
    let copy = json!({ "text": copy.text, "html": copy.html });
    let _ = document::eval(&format!("{COPY_SCRIPT} await send({copy});"));
}

#[component]
pub fn ShowArticleRows(post: Post) -> Element {
    let mut is_open = use_signal(|| false);
    let toasts = use_toasts();
    let sources = list_sources(&post);
    let label = format_source_label(sources.len());
    let copy = move |_| {
        copy_article(&post);
        toasts.show(
            IconName::CircleCheck,
            "The article is copied. Paste it in your website",
        );
    };
    rsx! {
        div { class: "divide-y divide-border border-y border-border",
            if !sources.is_empty() {
                button { r#type: "button", class: ROW, onclick: move |_| is_open.set(true),
                    "{label}"
                    ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
                }
            }
            button { r#type: "button", class: ROW, onclick: copy,
                "{COPY_LABEL}"
                ShowIcon { name: IconName::Copy, class: "size-5 shrink-0" }
            }
        }
        if is_open() {
            ShowSourceSheet { sources, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowSourceSheet(sources: Vec<ArticleSource>, on_close: EventHandler<()>) -> Element {
    rsx! {
        ShowSheet { label: "The sources", on_close,
            ShowSheetHead { title: "The sources", on_close }
            ul { class: "divide-y divide-border border-y border-border",
                for source in sources {
                    li { class: "flex flex-col gap-1 py-4",
                        p { class: "text-base font-semibold leading-6 text-foreground", "{source.name}" }
                        p { class: "break-words text-base leading-6 text-foreground/80", "{source.detail}" }
                        if let Some(link) = source.link {
                            a { href: "{link}", target: "_blank", rel: "noopener noreferrer", class: "inline-flex min-h-11 items-center self-start text-base font-semibold text-foreground underline underline-offset-4", aria_label: "Open the page: {source.detail}", "Open the page" }
                        }
                    }
                }
            }
        }
    }
}
