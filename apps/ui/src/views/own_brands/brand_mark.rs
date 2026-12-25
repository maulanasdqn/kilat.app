use dioxus::prelude::*;

const DARK_TEXT: &str = "#141414";
const LIGHT_TEXT: &str = "#ffffff";
const LIGHT_START: f64 = 0.179;

fn read_part(hex: &str, start: usize) -> Option<f64> {
    let part = hex.get(start..start + 2)?;
    let value = f64::from(u8::from_str_radix(part, 16).ok()?) / 255.0;
    let value = if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    };
    Some(value)
}

fn read_lightness(color: &str) -> Option<f64> {
    let hex = color.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    let (red, green, blue) = (read_part(hex, 0)?, read_part(hex, 2)?, read_part(hex, 4)?);
    Some(0.2126_f64.mul_add(red, 0.7152_f64.mul_add(green, 0.0722 * blue)))
}

pub fn format_mark_style(color: Option<&str>) -> Option<String> {
    let color = color?;
    let text = if read_lightness(color)? > LIGHT_START {
        DARK_TEXT
    } else {
        LIGHT_TEXT
    };
    Some(format!("background-color: {color}; color: {text}"))
}

pub fn find_first_letter(name: &str) -> String {
    let first = name.trim().chars().next().unwrap_or('k');
    first.to_uppercase().collect()
}

#[component]
pub fn ShowBrandMark(
    name: String,
    color: Option<String>,
    #[props(default = "size-12 text-xl")] class: &'static str,
) -> Element {
    let letter = find_first_letter(&name);
    let style = format_mark_style(color.as_deref()).unwrap_or_default();
    rsx! {
        span { class: "grid {class} shrink-0 place-items-center rounded-lg bg-primary font-bold text-primary-foreground", style, aria_hidden: true, "{letter}" }
    }
}

#[cfg(test)]
#[path = "brand_mark_tests.rs"]
mod tests;
