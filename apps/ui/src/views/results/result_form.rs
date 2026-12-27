use dioxus::prelude::*;

use crate::api::result_types::save_result;
use crate::api::result_types::ResultNumbers;
use crate::api::result_types::ResultRow;
use crate::browser::move_to_field;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::ShowPostPicture;
use crate::views::format::format_count;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::results::typed_number::parse_field;

const NAMES: [&str; 4] = ["Views", "Likes", "Comments", "Shares"];
const FIELD: &str = "h-14 w-full min-w-0 rounded-lg border border-foreground/40 bg-card px-4 \
    text-lg text-foreground outline-none focus:border-primary";
const HINT: &str = "Views are enough. Leave the others empty if you do not see them";
const ARTICLE_HINT: &str = "The statistics of your website show the views, for example Jetpack \
    or Google Analytics. WordPress does not count them without such a tool";
const ARTICLE_FIELDS: [usize; 2] = [0, 2];
const MISSING_VIEWS: &str = "Write the views first";

type Fields = [String; 4];

fn format_fields(numbers: Option<ResultNumbers>) -> Fields {
    let Some(numbers) = numbers else {
        return Fields::default();
    };
    let counts = [
        Some(numbers.views),
        numbers.likes,
        numbers.comments,
        numbers.shares,
    ];
    counts.map(|count| count.map(format_count).unwrap_or_default())
}

fn build_field_id(place: usize) -> String {
    format!("result-{}", NAMES[place].to_lowercase())
}

fn parse_numbers(fields: &Fields) -> Result<ResultNumbers, (usize, Problem)> {
    let mut counts = [None; 4];
    for (place, text) in fields.iter().enumerate() {
        let found = parse_field(text);
        counts[place] = found.map_err(|text| (place, Problem::build(NAMES[place], text)))?;
    }
    let views = counts[0].ok_or_else(|| (0, Problem::build(MISSING_VIEWS, "")))?;
    Ok(ResultNumbers {
        views,
        likes: counts[1],
        comments: counts[2],
        shares: counts[3],
    })
}

#[component]
pub fn ShowNumberForm(
    row: ResultRow,
    has_old: bool,
    on_save: EventHandler<(ResultRow, bool)>,
    on_close: EventHandler<()>,
) -> Element {
    let fields = use_signal(|| format_fields(row.numbers));
    let attempt = use_attempt();
    let shown = row.clone();
    let is_article = row.is_article;
    let hint = if is_article { ARTICLE_HINT } else { HINT };
    let save = move |event: FormEvent| {
        event.prevent_default();
        let row = row.clone();
        attempt.start(async move {
            let numbers = parse_numbers(&fields()).map_err(|(place, problem)| {
                move_to_field(&build_field_id(place));
                problem
            })?;
            on_save.call((save_result(&row, &numbers).await?, has_old));
            Ok(())
        });
    };
    rsx! {
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: save,
            ShowFormHead { row: shown }
            ShowProblemBox { attempt }
            ShowNumberFields { fields, is_article }
            p { id: "result-hint", class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{hint}" }
            ShowActionBar {
                ShowMainPart {
                    button { r#type: "submit", class: MAIN, disabled: attempt.is_running(), "Save the numbers" }
                }
                if has_old {
                    button { r#type: "button", class: SECOND, onclick: move |_| on_close.call(()), "Cancel" }
                }
            }
        }
    }
}

#[component]
fn ShowFormHead(row: ResultRow) -> Element {
    let (place, noun) = (row.place.get_name(), row.get_noun());
    let line = if row.is_article {
        "Write the views and the comments".to_string()
    } else {
        format!("Open it in {place}, and copy the numbers")
    };
    rsx! {
        div { class: "flex items-start justify-between gap-4",
            div { class: "min-w-0",
                h1 { tabindex: "-1", class: "{TITLE} outline-none", "How did this {noun} do?" }
                p { class: "mt-1 break-words text-base leading-6 text-foreground", "{row.title}" }
                p { class: "text-base leading-6 text-muted-foreground", "{line}" }
            }
            ShowPostPicture { image: row.image_source(), class: "size-16" }
        }
        if let Some(link) = row.link.clone() {
            a { href: "{link}", target: "_blank", rel: "noopener", class: SECOND, "Open the {noun} in {place}" }
        }
    }
}

#[component]
fn ShowNumberFields(fields: Signal<Fields>, is_article: bool) -> Element {
    let mut names: Vec<(usize, &str)> = NAMES.into_iter().enumerate().collect();
    names.retain(|(place, _)| !is_article || ARTICLE_FIELDS.contains(place));
    rsx! {
        div { class: "grid grid-cols-2 gap-3",
            for (place , name) in names {
                div { key: "{name}", class: "flex min-w-0 flex-col gap-2",
                    label { r#for: build_field_id(place), class: "text-[0.9375rem] font-semibold leading-6 text-foreground", "{name}" }
                    input { id: build_field_id(place), class: FIELD, r#type: "text", inputmode: "decimal", autocomplete: "off", maxlength: 20, aria_describedby: "result-hint",
                        value: "{fields.read()[place]}",
                        oninput: move |event| fields.write()[place] = event.value()
                    }
                }
            }
        }
    }
}
