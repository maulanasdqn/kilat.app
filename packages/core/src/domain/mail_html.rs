use super::mail_page::{MailLink, MailOffer, MailPart, MailRow, STOP_LABEL};

const FONT: &str = "font-family:Inter,-apple-system,'Segoe UI',Roboto,Arial,sans-serif;";
const BREAK: &str = "word-break:break-word;";
const TITLE: &str =
    "margin:0;font-size:28px;line-height:34px;font-weight:700;letter-spacing:-0.02em;color:#141414;";
const NAME: &str = "margin:0;font-size:18px;line-height:26px;font-weight:700;color:#141414;";
const LINE_NAME: &str = "margin:0;font-size:17px;line-height:26px;font-weight:600;color:#141414;";
const TEXT: &str = "margin:0;font-size:17px;line-height:26px;color:#3d3d3d;";
const NEXT_TEXT: &str = "margin:0;font-size:15px;line-height:22px;color:#3d3d3d;";
const NEXT_NAME: &str =
    "margin:0 0 16px;font-size:20px;line-height:28px;font-weight:700;color:#141414;";
const SMALL: &str = "margin:0;font-size:15px;line-height:22px;";
const BUTTON: &str = "display:block;padding:16px 20px;font-size:17px;line-height:24px;font-weight:600;text-align:center;text-decoration:none;border-radius:8px;";
const LINK: &str = "display:inline-block;padding:10px 0;font-size:16px;line-height:24px;font-weight:600;color:#141414;text-decoration:underline;";
const TABLE: &str =
    r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0""#;
const DARK: &str = "@media (prefers-color-scheme: dark) {\
.page{background:#141414 !important}\
.panel{background:#262626 !important}\
.strong{color:#ffffff !important}\
.soft{color:#d4d4d4 !important}\
.quiet{color:#adadad !important}\
.main{background:#ffffff !important;color:#141414 !important}\
.cell{background:#ffffff !important}\
.second{border-color:#8a8a8a !important;color:#ffffff !important}\
.line{border-color:#404040 !important}}";

const PICTURE_SPACES: [&str; 3] = ["0 6px 0 0", "0 3px", "0 0 0 6px"];
const FOUR_SPACES: [&str; 4] = ["0 6px 0 0", "0 4px 0 2px", "0 2px 0 4px", "0 0 0 6px"];

fn encode_html(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    let text = text.replace('>', "&gt;").replace('"', "&quot;");
    text.replace('\'', "&#39;")
}

fn write_words((tag, class, style): (&str, &str, &str), text: &str) -> String {
    let text = encode_html(text).replace('\n', "<br>");
    format!(r#"<{tag} class="{class}" style="{FONT}{BREAK}{style}">{text}</{tag}>"#)
}

fn write_link((class, style): (&str, &str), link: &MailLink) -> String {
    let (label, link) = (encode_html(&link.label), encode_html(&link.link));
    format!(r#"<a class="{class}" href="{link}" style="{FONT}{style}">{label}</a>"#)
}

fn write_main(link: &MailLink) -> String {
    let style = format!("{BUTTON}background:#141414;color:#ffffff;");
    let link = write_link(("main", &style), link);
    format!(
        r##"{TABLE}><tr><td class="cell" bgcolor="#141414" style="background:#141414;border-radius:8px;mso-padding-alt:16px 20px;">{link}</td></tr></table>"##
    )
}

fn write_second(link: &MailLink) -> String {
    let style = format!("{BUTTON}padding:15px 19px;border:1px solid #8a8a8a;color:#141414;");
    write_link(("second", &style), link)
}

fn write_section(title: &str, text: &str) -> String {
    let title = write_words(("h2", "strong", NAME), title);
    format!("{title}{}", write_words(("p", "soft", TEXT), text))
}

fn write_panel(words: &str) -> String {
    format!(
        r#"{TABLE}><tr><td class="panel" style="padding:16px;background:#f1f1f1;border-radius:8px;">{words}</td></tr></table>"#
    )
}

fn write_row(row: &MailRow, link: &str) -> String {
    let picture = row.picture.as_deref().map(encode_html);
    let picture = picture.map(|picture| {
        format!(
            r#"<td width="88" valign="top"><img src="{picture}" alt="" width="72" height="72" style="display:block;width:72px;height:72px;object-fit:cover;border-radius:8px;"></td>"#
        )
    });
    let title = write_words(("h2", "strong", NAME), &row.title);
    let style = format!("{SMALL}padding-top:4px;color:#3d3d3d;");
    let text = write_words(("p", "soft", &style), &row.text);
    let picture = picture.unwrap_or_default();
    format!(r#"{TABLE}><tr>{picture}<td valign="top">{title}{text}{link}</td></tr></table>"#)
}

fn write_line(title: &str, action: &MailLink) -> String {
    let title = write_words(("h2", "strong", LINE_NAME), title);
    let link = write_link(("strong", LINK), action);
    format!(
        r#"<div class="line" style="padding-top:16px;border-top:1px solid #d9d9d9;">{title}{link}</div>"#
    )
}

fn write_heading(text: &str) -> String {
    let text = write_words(("h2", "strong", NAME), text);
    format!(
        r#"<div class="line" style="padding-top:16px;border-top:1px solid #d9d9d9;">{text}</div>"#
    )
}

fn write_offer(offer: &MailOffer) -> String {
    let title = write_words(("h2", "strong", LINE_NAME), &offer.title);
    let text = write_words(("p", "soft", TEXT), &offer.text);
    let link = write_link(("strong", LINK), &offer.action);
    format!(
        r#"<div class="line" style="padding-top:16px;border-top:1px solid #d9d9d9;">{title}{text}{link}</div>"#
    )
}

fn write_next(offer: &MailOffer) -> String {
    let text = write_words(("p", "soft", NEXT_TEXT), &offer.text);
    let title = write_words(("h2", "strong", NEXT_NAME), &offer.title);
    write_panel(&format!("{text}{title}{}", write_main(&offer.action)))
}

fn write_pictures(links: &[String]) -> String {
    let (spaces, part, width): (&[&str], u8, u8) = if links.len() > PICTURE_SPACES.len() {
        (&FOUR_SPACES, 25, 121)
    } else {
        (&PICTURE_SPACES, 33, 164)
    };
    let cells = links.iter().zip(spaces).map(|(link, space)| {
        let link = encode_html(link);
        format!(
            r#"<td width="{part}%" valign="top" style="padding:{space};"><img src="{link}" alt="" width="{width}" style="display:block;width:100%;height:auto;border-radius:8px;"></td>"#
        )
    });
    let rest = (links.len()..spaces.len()).map(|_| r#"<td width="33%"></td>"#.to_string());
    let cells: String = cells.chain(rest).collect();
    format!("{TABLE}><tr>{cells}</tr></table>")
}

fn write_first_row(row: &MailRow) -> String {
    let words = write_row(row, "");
    let button = write_main(&row.action);
    write_panel(&format!(
        r#"{words}<div style="padding-top:16px;">{button}</div>"#
    ))
}

fn write_note(text: &str) -> String {
    let style = format!("{SMALL}color:#5c5c5c;");
    write_words(("p", "quiet", &style), text)
}

fn write_end(text: &str) -> String {
    let style = format!("{SMALL}padding-top:20px;border-top:1px solid #d9d9d9;color:#5c5c5c;");
    write_words(("p", "quiet line", &style), text)
}

fn write_part(part: &MailPart) -> String {
    match part {
        MailPart::Title(text) => write_words(("h1", "strong", TITLE), text),
        MailPart::Heading(text) => write_heading(text),
        MailPart::Text(text) => write_words(("p", "soft", TEXT), text),
        MailPart::Section { title, text } => write_section(title, text),
        MailPart::Panel { title, text } => write_panel(&write_section(title, text)),
        MailPart::Picture(link) => format!(
            r#"<img src="{}" alt="" width="520" style="display:block;width:100%;height:auto;border-radius:8px;">"#,
            encode_html(link)
        ),
        MailPart::Pictures(links) => write_pictures(links),
        MailPart::Offer(offer) => write_offer(offer),
        MailPart::Next(offer) => write_next(offer),
        MailPart::Link(link) => write_link(("strong", LINK), link),
        MailPart::Button(link) => write_main(link),
        MailPart::Second(link) => write_second(link),
        MailPart::FirstRow(row) => write_first_row(row),
        MailPart::Row(row) => write_row(row, &write_link(("strong", LINK), &row.action)),
        MailPart::Line { title, action } => write_line(title, action),
        MailPart::Note(text) => write_note(text),
        MailPart::End(text) => write_end(text),
        MailPart::Stop(link) => write_link(("strong", LINK), &MailLink::new(STOP_LABEL, link)),
    }
}

fn find_space(part: &MailPart, next: Option<&MailPart>) -> u8 {
    match (part, next) {
        (_, None) => 0,
        (MailPart::Title(_), Some(MailPart::Text(_)))
        | (MailPart::Line { .. }, Some(MailPart::Line { .. })) => 8,
        (MailPart::Button(_), Some(MailPart::Second(_) | MailPart::Note(_)))
        | (MailPart::End(_), Some(MailPart::Stop(_) | MailPart::Link(_))) => 12,
        _ => 24,
    }
}

pub fn build_html(subject: &str, parts: &[MailPart]) -> String {
    let rows = parts.iter().enumerate().map(|(place, part)| {
        let space = find_space(part, parts.get(place + 1));
        let words = write_part(part);
        format!(r#"<tr><td style="padding:0 0 {space}px;">{words}</td></tr>"#)
    });
    let (rows, subject) = (rows.collect::<String>(), encode_html(subject));
    format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="color-scheme" content="light dark"><meta name="supported-color-schemes" content="light dark"><title>{subject}</title><style>:root{{color-scheme:light dark}}{DARK}</style></head><body class="page" style="margin:0;background:#ffffff;"><main>{TABLE}><tr><td class="page" align="center" style="padding:24px 20px;background:#ffffff;">{TABLE} style="max-width:520px;text-align:left;">{rows}</table></td></tr></table></main></body></html>"#
    )
}

#[cfg(test)]
#[path = "mail_html_tests.rs"]
mod tests;
